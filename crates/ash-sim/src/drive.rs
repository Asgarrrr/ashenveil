//! Drives: the reasons to act that can own the turn of a creature (C21,
//! C22).

use core::num::NonZeroU64;

use ash_core::draw::{self, Draws, Purpose};

use crate::action::{Action, Offer};
use crate::own_state::OwnState;
use crate::perception::Perception;
use crate::regard::Regard;
use crate::species::Species;

/// C21: a reason to act that can own a turn. A species ranks them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Drive {
    /// Strike a threat (C21, C25). Spec 0005, S4 gives it a distance and
    /// an intention.
    AnswerAThreat,
    /// A choice among the offers with no target (C22). Always active.
    Roam,
}

impl Drive {
    /// The action of this drive when it is active, from what the entity
    /// perceives, its own state and its offers (ADR 0007). `None` when it
    /// is not active: the next drive chooses. Every draw comes from
    /// `draws`, the handle of the entity (ADR 0006).
    pub(crate) fn chosen(
        self,
        perception: &Perception<'_>,
        own_state: &OwnState<'_>,
        draws: &mut Draws,
        offers: &[Offer],
    ) -> Option<Action> {
        match self {
            Self::AnswerAThreat => answer_a_threat(perception, own_state, draws, offers),
            Self::Roam => Some(roam(draws, offers)),
        }
    }
}

/// C21, C22: an offered attack on an adjacent entity whose species the
/// entity regards as a threat. A draw for the purpose target picks among
/// several, in the order of the offers, clockwise from the north; a pick
/// among one draws nothing (C27). `None` with no such attack.
fn answer_a_threat(
    perception: &Perception<'_>,
    own_state: &OwnState<'_>,
    draws: &mut Draws,
    offers: &[Offer],
) -> Option<Action> {
    let from = perception.position(perception.viewer());
    let on_a_threat = |direction| {
        perception
            .occupant(from.step(direction))
            .is_some_and(|target| {
                let species = perception.species(target);
                species == Species::Character && own_state.regard(species) == Regard::Threat
            })
    };
    let attacks = offers
        .iter()
        .map(|offer| offer.action)
        .filter(|&action| matches!(action, Action::Attack(direction) if on_a_threat(direction)));
    pick_evenly(draws, Purpose::Target, attacks)
}

/// C22: one of `offers`, picked with a draw for the purpose roam. Attacks
/// are set aside before the pick. `offers` holds only actions the rules
/// allow, so the roam is never refused (R14). With no other offer it
/// crashes through `invariant!`: waiting is always possible.
fn roam(draws: &mut Draws, offers: &[Offer]) -> Action {
    let candidates = offers
        .iter()
        .map(|offer| offer.action)
        .filter(|action| !matches!(action, Action::Attack(_)));
    match pick_evenly(draws, Purpose::Roam, candidates) {
        Some(chosen) => chosen,
        None => ash_core::invariant!("the roam has no action to choose"),
    }
}

/// One of `candidates`, each about equally likely: the modulo bias of a few
/// choices out of 2^64 draws is negligible. A pick among several consumes
/// one draw for `purpose`; a pick among one consumes none (C22, C25, C27).
/// `None` when there is no candidate: nothing is drawn.
fn pick_evenly(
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
