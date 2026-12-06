//! Senses: how an entity perceives the other entities (C14 to C17). Every
//! entity knows the terrain (C16); the senses limit only what it perceives
//! of the other entities. Sight, and contact: an adjacent tile, or a strike
//! or a bump since the last turn of the entity.

use ash_core::entity::EntityId;
use ash_core::tile::{Direction, Terrain, TilePosition};

use crate::body::function::Value;
use crate::effect::Effect;
use crate::map::Map;
use crate::world::Store;

/// C14, C17: what the sight of an entity reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sight {
    /// C17: the whole map and every entity on it. The provisional setting
    /// of the characters (spec 0005, S5, amendment 6).
    WholeMap,
    /// C14: the entities at this many tiles or fewer, a diagonal step as
    /// one, on a straight line that crosses no wall.
    Reach(u32),
}

impl Sight {
    /// B16, B37: this sight multiplied by `see`, the value of see of the
    /// body, rounded down. A character perceives the whole map, which no
    /// value changes. With no see the reach is nothing: the entity senses by
    /// contact only, which `senses_across` gives on an adjacent tile (C14).
    pub(crate) fn multiplied_by(self, see: Value) -> Self {
        let Self::Reach(reach) = self else {
            return self;
        };
        let scaled = u64::from(reach)
            .checked_mul(u64::from(see.numerator()))
            .and_then(|reaching| reaching.checked_div(u64::from(see.denominator())))
            .and_then(|reaching| u32::try_from(reaching).ok());
        match scaled {
            Some(reach) => Self::Reach(reach),
            None => ash_core::invariant!("a reach of {reach} times {see:?} reaches no tile"),
        }
    }
}

/// C14: what a contact tells of the entity that made it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ContactKind {
    /// It attacked the holder, hit or miss (C10).
    Strike,
    /// Its move ran into the holder (R13). No harm (C10).
    Bump,
}

/// C14, C15, spec 0005, S7, amendments 3, 6 and 7: an entity struck or
/// bumped the holder since the last turn of the holder. The rule of the
/// attack or of the bump writes it; the rule that resolves the next turn of
/// the holder clears it. It is perception, never own state (C40).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Contact {
    /// The entity that struck or bumped.
    pub(crate) entity: EntityId,
    /// The tile it struck or bumped from, as it stood then.
    pub(crate) tile: TilePosition,
    pub(crate) kind: ContactKind,
}

/// C14, ADR 0007, clause 5: the contact that `toucher`, from the tile where
/// it stands, leaves in `touched`, which lives on.
pub(crate) fn touched(
    store: &Store,
    toucher: EntityId,
    touched: EntityId,
    kind: ContactKind,
) -> Effect {
    Effect::Contact {
        entity: touched,
        contact: Contact {
            entity: toucher,
            tile: store.position(toucher),
            kind,
        },
    }
}

/// C14: the end of the contacts of `entity` at the end of its turn.
/// Nothing when it holds none.
pub(crate) fn ended(store: &Store, entity: EntityId) -> Option<Effect> {
    (!store.contacts(entity).is_empty()).then_some(Effect::EndContacts { entity })
}

/// C14: whether `viewer` senses `entity`, both embodied: by its sight, or
/// by contact on an adjacent tile. An entity senses itself. A strike or a
/// bump since the last turn of `viewer` gives only the tile it came from,
/// not the entity where it stands now, so it gives no death (C15, C31).
pub(crate) fn senses(store: &Store, viewer: EntityId, entity: EntityId) -> bool {
    viewer == entity
        || senses_across(
            store.map(),
            store.sight(viewer),
            store.position(viewer),
            store.position(entity),
        )
}

/// Spec 0005, S7, amendment 3: the tile that the last of `contacts` made by
/// `entity` gives, when there is one.
pub(crate) fn contact_tile(contacts: &[Contact], entity: EntityId) -> Option<TilePosition> {
    contacts
        .iter()
        .rev()
        .find(|contact| contact.entity == entity)
        .map(|contact| contact.tile)
}

/// C14, C33: what `contacts` tell of `entity`: a strike when it struck at
/// least once, a bump when it only bumped, `None` when it did neither.
pub(crate) fn contact_kind(contacts: &[Contact], entity: EntityId) -> Option<ContactKind> {
    let mut kinds = contacts
        .iter()
        .filter(|contact| contact.entity == entity)
        .map(|contact| contact.kind);
    let first = kinds.next()?;
    Some(
        if first == ContactKind::Strike || kinds.any(|kind| kind == ContactKind::Strike) {
            ContactKind::Strike
        } else {
            ContactKind::Bump
        },
    )
}

/// C14: whether an entity with `sight` on `from` senses another entity on
/// `to`. It draws at most one line of sight.
pub(crate) fn senses_across(map: &Map, sight: Sight, from: TilePosition, to: TilePosition) -> bool {
    let reach = match sight {
        Sight::WholeMap => return true,
        Sight::Reach(reach) => reach,
    };
    let tiles = from.x.abs_diff(to.x).max(from.y.abs_diff(to.y));
    is_adjacent(map, from, to) || (tiles <= reach && in_sight(map, from, to))
}

/// Adjacent (`CONTEXT.md`): one move joins `from` to `to` (R11, #37).
pub(crate) fn is_adjacent(map: &Map, from: TilePosition, to: TilePosition) -> bool {
    Direction::ALL
        .into_iter()
        .any(|direction| from.step(direction) == to && map.allows_move(from, direction))
}

/// C14, read in the Context of spec 0005: whether the straight line between
/// the centers of `from` and `to` crosses no wall. A wall blocks it when the
/// line crosses the inside of its tile. A line through the corner point of
/// four tiles passes between the two tiles it only touches: it is blocked
/// when both are walls. The rule is geometric, so it is the same in both
/// directions.
///
/// A tile is a square of side 1 around its center. The line, of direction
/// (dx, dy), lies at a distance from the center of a tile proportional to
/// `cross`, and the half-width of the square across the line is
/// proportional to (|dx| + |dy|) / 2: the line crosses the inside when
/// `2 |cross|` is below `|dx| + |dy|`, and touches a corner when it is
/// equal. Only the tiles between the two, by their coordinates, can meet
/// the line between its ends.
pub(crate) fn in_sight(map: &Map, from: TilePosition, to: TilePosition) -> bool {
    let dx = difference(to.x, from.x);
    let dy = difference(to.y, from.y);
    let span = exact(dx.unsigned_abs().checked_add(dy.unsigned_abs()));
    for y in from.y.min(to.y)..=from.y.max(to.y) {
        for x in from.x.min(to.x)..=from.x.max(to.x) {
            let tile = TilePosition { x, y, z: from.z };
            if tile == from || tile == to || map.terrain(tile) == Terrain::Floor {
                continue;
            }
            let cross = exact(
                dx.checked_mul(difference(y, from.y))
                    .zip(dy.checked_mul(difference(x, from.x)))
                    .and_then(|(along, across)| along.checked_sub(across)),
            );
            let twice = exact(cross.unsigned_abs().checked_mul(2));
            if twice < span {
                return false;
            }
            if twice == span && map.terrain(across_the_corner(tile, cross, dx, dy)) == Terrain::Wall
            {
                return false;
            }
        }
    }
    true
}

/// The tile across the corner point of `tile` that the line touches: the
/// other tile the line passes between there. Its corner (x + ex / 2,
/// y + ey / 2) lies on the line when `2 cross + dx ey - dy ex` is zero.
fn across_the_corner(tile: TilePosition, cross: i128, dx: i128, dy: i128) -> TilePosition {
    let corners = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
    let on_the_line = |&(ex, ey): &(i32, i32)| {
        let offset = dx
            .checked_mul(i128::from(ey))
            .zip(dy.checked_mul(i128::from(ex)))
            .and_then(|(along, across)| along.checked_sub(across));
        cross
            .checked_mul(2)
            .zip(offset)
            .and_then(|(twice, offset)| twice.checked_add(offset))
            == Some(0)
    };
    let Some((ex, ey)) = corners.into_iter().find(on_the_line) else {
        ash_core::invariant!("the line touches no corner of {tile:?}")
    };
    match (tile.x.checked_add_signed(ex), tile.y.checked_add_signed(ey)) {
        (Some(x), Some(y)) => TilePosition { x, y, z: tile.z },
        _ => ash_core::invariant!("no tile lies across the corner of {tile:?}"),
    }
}

/// `to - from`, which no coordinate can overflow.
fn difference(to: u32, from: u32) -> i128 {
    exact(i128::from(to).checked_sub(i128::from(from)))
}

/// `value`, which the coordinates of a map never overflow.
fn exact<T>(value: Option<T>) -> T {
    match value {
        Some(value) => value,
        None => ash_core::invariant!("a line of sight overflows"),
    }
}
