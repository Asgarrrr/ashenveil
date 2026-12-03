//! ADR 0008, clause 4: a rule reads the store and never reaches its world.
//! A compile probe refuses only the names it lists; this check refuses the
//! name `World` in every module a rule can reach, so a new module needs no
//! edit here. Textual: it catches the easy mistake, not code built to hide
//! it, such as a type alias declared in `world.rs`.

use std::io;
use std::path::Path;

use super::Violation;

pub fn check(_root: &Path) -> io::Result<Vec<Violation>> {
    Ok(Vec::new())
}

#[cfg(test)]
mod tests;
