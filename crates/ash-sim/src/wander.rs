//! The wander: the controller of a neutral creature, a random choice among
//! the actions the rules allow (R14, A13).

use core::num::NonZeroU64;

use ash_core::draw::{self, Draws, Purpose};

use crate::action::{Action, Offer};

/// The action of one of `offers`, picked with a draw for the purpose roam.
/// Attacks are set aside before the pick: a neutral creature never attacks
/// (A13).
/// `offers` holds only actions the rules allow, so the wander is never
/// refused (R14). Empty `offers` crash through `invariant!`: waiting is
/// always possible.
pub fn choose(draws: &mut Draws, offers: &[Offer]) -> Action {
    let candidates = offers
        .iter()
        .map(|offer| offer.action)
        .filter(|action| !matches!(action, Action::Attack(_)));
    match pick_evenly(draws, Purpose::Roam, candidates) {
        Some(chosen) => chosen,
        None => ash_core::invariant!("the wander has no action to choose"),
    }
}

/// One of `candidates`, each about equally likely: the modulo bias of a few
/// choices out of 2^64 draws is negligible. A pick among several consumes
/// one draw for `purpose`; a pick among one consumes none (C22, C25, C27).
/// `None` when there is no candidate: nothing is drawn.
pub(crate) fn pick_evenly(
    draws: &mut Draws,
    purpose: Purpose,
    mut candidates: impl Iterator<Item = Action> + Clone,
) -> Option<Action> {
    let count = candidates.clone().count();
    let index = match count {
        0 => return None,
        1 => 0,
        _ => {
            let Some(several) = u64::try_from(count).ok().and_then(NonZeroU64::new) else {
                ash_core::invariant!("{count} candidates outnumber a draw")
            };
            let drawn = draw::below(draws.next(purpose), several);
            match usize::try_from(drawn) {
                Ok(index) => index,
                Err(_) => ash_core::invariant!("the draw {drawn} picks none of {count} candidates"),
            }
        }
    };
    match candidates.nth(index) {
        Some(action) => Some(action),
        None => ash_core::invariant!("the index {index} picks none of {count} candidates"),
    }
}
