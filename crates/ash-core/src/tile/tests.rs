use super::*;

#[test]
#[should_panic(expected = "invariant violated")]
fn stepping_out_of_the_coordinate_range_crashes() {
    let _ = TilePosition { x: 0, y: 5, z: 0 }.step(Direction::West);
}
