//! The aimed attack of a test at a part of the entity east of the actor
//! (B26), where every world of `world/duel.rs` and `world/ambush.rs` puts
//! the entity a test strikes.

use ash_core::tile::Direction;
use ash_sim::action::Action;
use ash_sim::body::plan::Part;

/// B26: the aimed attack at `part` of the entity east of the actor.
pub fn aim_east(part: Part) -> Action {
    Action::Attack {
        direction: Direction::East,
        aim: Some(part),
    }
}
