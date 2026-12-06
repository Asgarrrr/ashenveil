//! B24: a blood mark, what an entity that bleeds leaves on each tile it
//! leaves. Plain data in its own module (ADR 0001, point 7); the rule that
//! leaves one takes `&Store` (ADR 0008, clause 3).

use alloc::vec::Vec;

use ash_core::entity::EntityId;
use ash_core::tile::TilePosition;

use crate::body;
use crate::effect::Effect;
use crate::perception::{ChangeKind, PerceivedChange};
use crate::world::Store;

/// B24: blood on a tile. A mark, not an entity: at most one per tile, it
/// never acts, never blocks and takes no turn. It names no one and never
/// fades in this version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BloodMark {
    pub position: TilePosition,
}

impl BloodMark {
    /// ADR 0001, point 5: the explicit key of the order of the marks, row by
    /// row from the north, each row from the west, as the terrain is. The
    /// tile is the whole key: at most one mark lies on it.
    pub(crate) fn key(self) -> (u32, u32, u32) {
        let TilePosition { x, y, z } = self.position;
        (z, y, x)
    }
}

/// B24, R13: the effects of the step of `entity` off the tile `left`, which
/// it stood on: a blood mark there when it bleeds now and no mark lies there
/// yet, and every character perceives it as it is left (D4). Nothing for an
/// entity that does not bleed, or for a tile already marked.
pub(crate) fn left(store: &Store, entity: EntityId, left: TilePosition) -> Vec<Effect> {
    if !leaves_blood(store, entity, left) {
        return Vec::new();
    }
    let mark = BloodMark { position: left };
    alloc::vec![
        Effect::LeaveBloodMark(mark),
        Effect::Perceive(PerceivedChange {
            time: store.clock(),
            entity,
            kind: ChangeKind::BloodMark(mark),
        }),
    ]
}

/// B24: whether the step of `entity` off `left` leaves blood there: it
/// bleeds now, and no mark lies there yet. A wound that stopped at this time
/// has already left the store (B23, reading 7).
fn leaves_blood(store: &Store, entity: EntityId, left: TilePosition) -> bool {
    let mark = BloodMark { position: left };
    body::drain_of(store, entity, store.clock()).bleeds()
        && store
            .blood_marks()
            .binary_search_by_key(&mark.key(), |held| held.key())
            .is_err()
}

#[cfg(test)]
mod tests;
