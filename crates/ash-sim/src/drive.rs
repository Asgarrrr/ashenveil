//! Drives: the reasons to act that can own the turn of a creature (C21,
//! C22).

use core::num::NonZeroU64;

use alloc::vec::Vec;

use ash_core::draw::{self, Purpose};
use ash_core::entity::EntityId;

use crate::action::{Action, Offer};
use crate::intention::{self, Intention};
use crate::own_state::OwnState;
use crate::perception::Perception;
use crate::world::Draws;

/// C21: a reason to act that can own a turn. A species ranks them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Drive {
    /// Answer a threat: warn it in the band, pursue and strike it in the
    /// critical zone, with an intention (C21, C25).
    AnswerAThreat,
    /// A choice among the offers with no target (C22). Always active.
    Roam,
}

impl Drive {
    /// The action and the intention this drive chooses when it is active,
    /// from what the entity perceives, its own state, the entities it
    /// ignores and its offers (ADR 0007). `None` when it is not active: the
    /// next drive chooses. A give-up adds its target to `ignored` when no
    /// end of the ignoring holds at this turn (C33).
    /// Every draw comes from `draws`, the handle of the entity (ADR 0006).
    /// The roam has no target, so it holds no intention (C22).
    pub(crate) fn chosen(
        self,
        perception: &Perception<'_>,
        own_state: &OwnState<'_>,
        ignored: &mut Vec<EntityId>,
        draws: &mut Draws,
        offers: &[Offer],
    ) -> Option<(Action, Option<Intention>)> {
        match self {
            Self::AnswerAThreat => {
                intention::answer_a_threat(perception, own_state, ignored, draws, offers)
                    .map(|(action, intention)| (action, Some(intention)))
            }
            Self::Roam => Some((roam(draws, offers), None)),
        }
    }
}

/// C22: one of `offers`, picked with a draw for the purpose roam. Attacks,
/// aimed ones included, and warns are set aside before the pick. `offers`
/// holds only actions the rules allow, so the roam is never refused (R14).
/// With no other offer it crashes through `invariant!`: waiting is always
/// possible.
pub(crate) fn roam(draws: &mut Draws, offers: &[Offer]) -> Action {
    let candidates = offers
        .iter()
        .map(|offer| offer.action)
        .filter(|action| !matches!(action, Action::Attack { .. } | Action::Warn(_)));
    match pick_evenly(draws, Purpose::Roam, candidates) {
        Some(chosen) => chosen,
        None => ash_core::invariant!("the roam has no action to choose"),
    }
}

/// One of `candidates`, each about equally likely: the modulo bias of a few
/// choices out of 2^64 draws is negligible. A pick among several consumes
/// one draw for `purpose`; a pick among one consumes none (C22, C25, C27).
/// `None` when there is no candidate: nothing is drawn.
pub(crate) fn pick_evenly<T>(
    draws: &mut Draws,
    purpose: Purpose,
    mut candidates: impl Iterator<Item = T> + Clone,
) -> Option<T> {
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
        Some(candidate) => Some(candidate),
        None => ash_core::invariant!("the index {index} picks none of {count} candidates"),
    }
}
