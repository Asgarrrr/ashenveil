//! Keyed draws (ADR 0006): a draw is a pure function of the world seed, a
//! purpose, a subject and an index. This module holds no draw handle: a
//! public constructor here would let every rule build one (ADR 0006,
//! clause 5).

use core::num::NonZeroU64;

use crate::entity::EntityId;

/// What a draw decides. A closed set: each purpose keeps its code for good,
/// and its subject is an entity (ADR 0006, clause 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Whether an attack hits (A6). Its subject is the attacker (C42).
    Attack,
    /// Which action a roaming creature takes (A13).
    Roam,
    /// Which of several nearest threats becomes the target (C27).
    Target,
    /// Which of several steps of a shortest path a creature takes (C25).
    Step,
    /// Which part a plain hit lands on (B25). Its subject is the attacker
    /// (B46).
    HitLocation,
    /// Which of several parts a creature with an aim names (B43). Its
    /// subject is the creature that aims (B46).
    Aim,
}

impl Purpose {
    /// Every purpose. A handle keeps one count for each.
    pub const ALL: [Self; 6] = [
        Self::Attack,
        Self::Roam,
        Self::Target,
        Self::Step,
        Self::HitLocation,
        Self::Aim,
    ];

    /// Its explicit code, never renumbered (ADR 0006, clause 2).
    pub const fn code(self) -> u64 {
        match self {
            Self::Attack => 1,
            Self::Roam => 2,
            Self::Target => 3,
            Self::Step => 4,
            Self::HitLocation => 5,
            Self::Aim => 6,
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

#[cfg(test)]
mod tests;
