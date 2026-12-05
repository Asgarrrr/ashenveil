use super::*;

/// B4, B9: the halves the three states of a carrier give: unhurt, hurt, out
/// of use. The numbers are the design's: a changed one must fail here.
const HALVES: [u32; 3] = [2, 1, 0];

/// B4, reading 3: three carriers, one in each state, over the denominator
/// 6. All of them takes the lowest, any of them the highest, a share each
/// the mean.
#[test]
fn the_three_combines_over_the_three_carrier_values() {
    assert_eq!(Combine::AllOfThem.numerator(&HALVES), 0);
    assert_eq!(Combine::AnyOfThem.numerator(&HALVES), 6);
    assert_eq!(Combine::AShareEach.numerator(&HALVES), 3);
}

/// B4: with one carrier the three combines agree, on its own halves. A
/// combine that scaled the lowest or the highest by one carrier too many
/// would part from the mean here.
#[test]
fn one_carrier_combines_into_its_own_halves() {
    for half in HALVES {
        for combine in [Combine::AllOfThem, Combine::AnyOfThem, Combine::AShareEach] {
            assert_eq!(combine.numerator(&[half]), half, "{combine:?}, {half}");
        }
    }
}

/// B13: nothing is a numerator of zero. All of them loses the function as
/// soon as one carrier is out of use; any of them only once every carrier
/// is; a share each keeps a share of the others.
#[test]
fn a_combine_gives_nothing_only_where_its_carriers_do() {
    assert_eq!(Combine::AllOfThem.numerator(&[2, 0]), 0);
    assert_eq!(Combine::AnyOfThem.numerator(&[2, 0]), 4);
    assert_eq!(Combine::AShareEach.numerator(&[2, 0]), 2);
    for combine in [Combine::AllOfThem, Combine::AnyOfThem, Combine::AShareEach] {
        assert_eq!(combine.numerator(&[0, 0, 0]), 0, "{combine:?}");
    }
}
