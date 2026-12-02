//! Keyed draws (ADR 0006): a draw is a pure function of the world seed, a
//! purpose, a subject and an index. A rule and a controller receive draws
//! through a handle bound to one subject; none of them holds the seed.

use core::num::NonZeroU64;
use core::ops::Range;

use crate::entity::EntityId;

/// What a draw decides. A closed set: each purpose keeps its code for good,
/// and its subject is an entity (ADR 0006, clause 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Whether an attack hits (A6). Its subject is the attacker (C42).
    Attack,
    /// Which action a roaming creature takes (A13).
    Roam,
    /// Which of several attacks a creature takes (A13).
    Target,
}

impl Purpose {
    /// Every purpose. A handle keeps one count for each.
    pub const ALL: [Self; 3] = [Self::Attack, Self::Roam, Self::Target];

    /// Its explicit code, never renumbered (ADR 0006, clause 2).
    pub const fn code(self) -> u64 {
        match self {
            Self::Attack => 1,
            Self::Roam => 2,
            Self::Target => 3,
        }
    }
}

/// The draw of `seed`, `purpose`, `subject` and `index`: Threefry2x64-20
/// with the seed and the purpose code as its key, the subject and the index
/// as its counter, each in its own word (ADR 0006, clause 7). The first
/// output word is the draw.
pub fn draw(seed: u64, purpose: Purpose, subject: EntityId, index: u64) -> u64 {
    let [value, _] = threefry2x64_20([u64::from(subject.get()), index], [seed, purpose.code()]);
    value
}

/// `draw` mapped to one of `n` values, from 0: its remainder modulo `n`
/// (spec 0005). The bias is at most `n` in 2^64.
pub fn below(draw: u64, n: NonZeroU64) -> u64 {
    draw % n
}

/// Threefry2x64 with 20 rounds, as Random123 publishes it
/// (`include/Random123/threefry.h`).
fn threefry2x64_20(counter: [u64; 2], key: [u64; 2]) -> [u64; 2] {
    // The left rotations of the eight rounds, used again every eight.
    const ROTATIONS: [u32; 8] = [16, 42, 12, 31, 16, 32, 24, 21];
    const PARITY: u64 = 0x1bd1_1bda_a9fc_1a22;
    let schedule = [key[0], key[1], PARITY ^ key[0] ^ key[1]];
    // Injection `s` follows round `4s - 1` and adds the schedule words
    // `s mod 3` and `s + 1 mod 3`, then `s` to the second word.
    let injections = [
        (1, schedule[1], schedule[2]),
        (2, schedule[2], schedule[0]),
        (3, schedule[0], schedule[1]),
        (4, schedule[1], schedule[2]),
        (5, schedule[2], schedule[0]),
    ];
    let mut x0 = counter[0].wrapping_add(schedule[0]);
    let mut x1 = counter[1].wrapping_add(schedule[1]);
    for ((s, first, second), rotations) in injections.into_iter().zip(ROTATIONS.chunks(4).cycle()) {
        for &rotation in rotations {
            x0 = x0.wrapping_add(x1);
            x1 = x1.rotate_left(rotation) ^ x0;
        }
        x0 = x0.wrapping_add(first);
        x1 = x1.wrapping_add(second).wrapping_add(s);
    }
    [x0, x1]
}

/// The draws of one subject, in index order for each purpose, from its saved
/// counts (ADR 0006, clause 5). The effects of a turn carry the handle, and
/// `apply` installs the counts it consumed: no rule writes an index.
///
/// No `Clone`: a controller could draw on a copy, read the value, and then
/// choose whether to draw it on its own handle. No `PartialEq`: an equality
/// would compare the seed, and no rule reads the seed.
pub struct Draws {
    seed: u64,
    subject: EntityId,
    /// Each purpose with the indices this handle consumed for it: from its
    /// saved count to its count after the draws of this handle.
    consumed: [(Purpose, Range<u64>); Purpose::ALL.len()],
}

impl Draws {
    /// The handle of `subject`, whose saved count for each purpose is
    /// `saved(purpose)`.
    pub fn new(seed: u64, subject: EntityId, saved: impl Fn(Purpose) -> u64) -> Self {
        Self {
            seed,
            subject,
            consumed: Purpose::ALL.map(|purpose| {
                let count = saved(purpose);
                (purpose, count..count)
            }),
        }
    }

    /// The subject every draw of this handle belongs to.
    pub fn subject(&self) -> EntityId {
        self.subject
    }

    /// The next draw of `purpose`. Its index is consumed.
    pub fn next(&mut self, purpose: Purpose) -> u64 {
        let Some((_, consumed)) = self.consumed.iter_mut().find(|(of, _)| *of == purpose) else {
            crate::invariant!("{purpose:?} is missing from `Purpose::ALL`")
        };
        let value = draw(self.seed, purpose, self.subject, consumed.end);
        match consumed.end.checked_add(1) {
            Some(next) => consumed.end = next,
            None => crate::invariant!("{:?} drew every index of {purpose:?}", self.subject),
        }
        value
    }

    /// The indices this handle consumed for each purpose, from its saved
    /// count to its count after.
    pub fn consumed(&self) -> impl Iterator<Item = (Purpose, Range<u64>)> + '_ {
        self.consumed.iter().cloned()
    }
}

/// Every field but the seed: a rule that prints its handle must not read
/// the seed through it (ADR 0006, clause 5).
impl core::fmt::Debug for Draws {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Draws")
            .field("subject", &self.subject)
            .field("consumed", &self.consumed)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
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
    /// 3. No code is renumbered, and no two purposes share one.
    #[test]
    fn each_purpose_keeps_its_explicit_code() {
        assert_eq!(Purpose::ALL.map(Purpose::code), [1, 2, 3]);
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

    /// ADR 0006, clauses 3 to 5: a handle gives the draws of each purpose in
    /// index order from its saved count, and reports the indices it
    /// consumed. A draw at another index would consume a key twice.
    #[test]
    fn a_handle_gives_the_draws_of_a_purpose_in_index_order_from_its_saved_count() {
        let (seed, subject) = (0xa409_3822_299f_31d0, EntityId::new(7));
        let saved = |purpose: Purpose| purpose.code() * 10;
        for drawn in Purpose::ALL {
            let mut draws = Draws::new(seed, subject, saved);
            let values = [0, 1, 2].map(|_| draws.next(drawn));

            let from = saved(drawn);
            assert_eq!(
                values,
                [0, 1, 2].map(|ahead| draw(seed, drawn, subject, from + ahead)),
                "{drawn:?}"
            );
            let consumed: Vec<_> = draws.consumed().collect();
            let expected = Purpose::ALL.map(|purpose| {
                let count = saved(purpose);
                let taken = if purpose == drawn { 3 } else { 0 };
                (purpose, count..count + taken)
            });
            assert_eq!(consumed, expected, "{drawn:?}");
        }
    }

    /// ADR 0006, clause 5: no rule holds the seed. A rule can print the
    /// handle it holds, so the debug form shows no seed, in any notation.
    #[test]
    fn the_debug_form_of_a_handle_shows_no_seed() {
        for seed in [u64::MAX, 0xa409_3822_299f_31d0] {
            let draws = Draws::new(seed, EntityId::new(7), |_| 0);
            for shown in [format!("{draws:?}"), format!("{draws:#?}")] {
                for notation in [format!("{seed}"), format!("{seed:x}"), format!("{seed:X}")] {
                    assert!(!shown.contains(&notation), "{shown}");
                }
            }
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
}
