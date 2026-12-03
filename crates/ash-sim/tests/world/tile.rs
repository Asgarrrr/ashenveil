//! A tile of the ground level, for the tests that name tiles by their
//! coordinates.

use ash_core::tile::TilePosition;

pub fn at(x: u32, y: u32) -> TilePosition {
    TilePosition { x, y, z: 0 }
}
