//! The wander: the controller of a neutral creature, a random choice among
//! the actions the rules allow (R14, A13).

use ash_core::rng::Rng;

use crate::action::{Action, Offer};

/// The action of one of `offers`, drawn from `rng`. Returns the RNG state
/// after the draw and leaves `rng` as it was (F4).
/// Attacks are set aside before the draw: a neutral creature never attacks
/// (A13).
/// `offers` holds only actions the rules allow, so the wander is never
/// refused (R14). Empty `offers` crash through `invariant!`: waiting is
/// always possible.
pub fn choose(rng: &Rng, offers: &[Offer]) -> (Action, Rng) {
    let candidates = offers
        .iter()
        .map(|offer| offer.action)
        .filter(|action| !matches!(action, Action::Attack(_)));
    match pick_evenly(rng, candidates) {
        Some(chosen) => chosen,
        None => ash_core::invariant!("the wander has no action to choose"),
    }
}

/// One draw from `rng` picks one of `candidates`, each about equally likely:
/// the modulo bias of a few choices out of 2^64 draws is negligible. Returns
/// the action and the RNG state after the draw, and leaves `rng` as it was
/// (F4). `None` when there is no candidate: nothing is drawn.
pub(crate) fn pick_evenly(
    rng: &Rng,
    mut candidates: impl Iterator<Item = Action> + Clone,
) -> Option<(Action, Rng)> {
    let count = candidates.clone().count();
    if count == 0 {
        return None;
    }
    let mut after = rng.clone();
    let draw = after.next_u64();
    let chosen = u64::try_from(count)
        .ok()
        .and_then(|count| draw.checked_rem(count))
        .and_then(|index| usize::try_from(index).ok())
        .and_then(|index| candidates.nth(index));
    match chosen {
        Some(action) => Some((action, after)),
        None => ash_core::invariant!("the draw {draw} picks none of {count} candidates"),
    }
}
