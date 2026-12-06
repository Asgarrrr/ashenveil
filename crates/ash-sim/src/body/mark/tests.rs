use super::*;

fn mark(x: u32, y: u32) -> BloodMark {
    BloodMark {
        position: TilePosition { x, y, z: 0 },
    }
}

/// ADR 0001, point 5: the key orders the marks row by row from the north,
/// each row from the west, as the terrain is: a row comes before a later
/// row whatever their columns.
#[test]
fn the_key_orders_the_marks_row_by_row_from_the_north_each_row_from_the_west() {
    let mut marks = [mark(1, 2), mark(3, 1), mark(2, 2), mark(9, 0)];
    marks.sort_unstable_by_key(|&held| held.key());

    assert_eq!(marks, [mark(9, 0), mark(3, 1), mark(1, 2), mark(2, 2)]);
}
