use super::*;

/// Random123, `tests/kat_vectors`, lines 68 to 70: counter words, key
/// words, expected words.
const KNOWN_ANSWERS: [([u64; 2], [u64; 2], [u64; 2]); 3] = [
    (
        [0x0000_0000_0000_0000, 0x0000_0000_0000_0000],
        [0x0000_0000_0000_0000, 0x0000_0000_0000_0000],
        [0xc2b6_e3a8_c2c6_9865, 0x6f81_ed42_f350_084d],
    ),
    (
        [0xffff_ffff_ffff_ffff, 0xffff_ffff_ffff_ffff],
        [0xffff_ffff_ffff_ffff, 0xffff_ffff_ffff_ffff],
        [0xe02c_b7c4_d95d_277a, 0xd066_33d0_893b_8b68],
    ),
    (
        [0x243f_6a88_85a3_08d3, 0x1319_8a2e_0370_7344],
        [0xa409_3822_299f_31d0, 0x082e_fa98_ec4e_6c89],
        [0x263c_7d30_bb0f_0af1, 0x56be_8361_d331_1526],
    ),
];

#[test]
fn threefry2x64_20_gives_the_known_answers_of_random123() {
    for (counter, key, expected) in KNOWN_ANSWERS {
        assert_eq!(threefry2x64_20(counter, key), expected, "{counter:x?}");
    }
}

/// ADR 0006, clause 2, as spec 0005 reads it: attack 1, roam 2, target
/// 3, step 4, hit location 5 and aim 6. No code is renumbered, and no two
/// purposes share one.
#[test]
fn each_purpose_keeps_its_explicit_code() {
    assert_eq!(Purpose::ALL.map(Purpose::code), [1, 2, 3, 4, 5, 6]);
}

/// ADR 0006, clause 7: the key is the seed, then the purpose code; the
/// counter is the subject, then the index; the draw is the first output
/// word. Each case gives its four words distinct values, so a swap of
/// two words, or the second output word, gives another draw.
#[test]
fn a_draw_is_the_first_word_of_threefry_on_the_seed_code_subject_and_index() {
    for (seed, purpose, subject, index) in [
        (
            0xa409_3822_299f_31d0,
            Purpose::Attack,
            0x243f_6a88,
            0x1319_8a2e,
        ),
        (u64::MAX, Purpose::Roam, 7, 0),
        (0, Purpose::Target, 1, 2),
    ] {
        let [first, _] = threefry2x64_20([u64::from(subject), index], [seed, purpose.code()]);
        assert_eq!(
            draw(seed, purpose, EntityId::new(subject), index),
            first,
            "seed {seed:x}: {purpose:?}, subject {subject}, index {index}"
        );
    }
}

/// Each pinned key word serves as a seed. Changing one of the purpose,
/// the subject or the index changes the draw.
#[test]
fn two_purposes_two_subjects_or_two_indices_give_different_draws() {
    let (first, second) = (EntityId::new(0), EntityId::new(1));
    for seed in KNOWN_ANSWERS.map(|(_, [seed, _], _)| seed) {
        let base = draw(seed, Purpose::Attack, first, 0);
        for (purpose, subject, index) in [
            (Purpose::Roam, first, 0),
            (Purpose::Target, first, 0),
            (Purpose::Attack, second, 0),
            (Purpose::Attack, first, 1),
        ] {
            assert_ne!(
                draw(seed, purpose, subject, index),
                base,
                "seed {seed:x}: {purpose:?}, {subject:?}, index {index}"
            );
        }
    }
}
