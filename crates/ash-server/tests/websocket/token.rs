//! The resume token of a test that needs an outcome of the draws of its
//! world. Under the test entries `serve_with_*`, the world a token starts
//! draws from `world_seed(token)`, so the test finds its token by a
//! predicate on that seed (ADR 0006, Consequences), never by a literal
//! chosen for its outcome. Under `serve`, no test knows the seed of a world.

use ash_protocol::message::ResumeToken;

/// The tokens a search tries. A predicate that none of them accepts fails
/// the test by name, in under a minute for a predicate on a run, instead
/// of hanging it.
const SEARCHED: u128 = 10_000;

/// The first token whose world seed `wanted` accepts.
#[track_caller]
pub fn token_where(wanted: impl Fn(u64) -> bool) -> ResumeToken {
    let found = (0..SEARCHED)
        .map(ResumeToken)
        .find(|&token| wanted(ash_server::world_seed(token)));
    // A `let else`, not a closure: a closure would report its own line in
    // place of the test that asked for the token.
    let Some(token) = found else {
        panic!("no token below {SEARCHED} starts the world the test needs");
    };
    token
}
