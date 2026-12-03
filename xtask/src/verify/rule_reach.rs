//! ADR 0008, clause 4: a rule reads the store and never reaches its world.
//! A compile probe refuses only the names it lists; this check refuses the
//! name `World` in every module a rule can reach, so a new module needs no
//! edit here. Textual: it catches the easy mistake, not code built to hide
//! it, such as a type alias declared in `world.rs`.

use std::io;
use std::path::Path;

use super::{Violation, read_file, relative, repository_files};

const SIM_SRC: &str = "crates/ash-sim/src";
/// The world itself names `World`; every other module of the crate is in
/// reach of a rule, or may become so.
const WORLD: &str = "crates/ash-sim/src/world.rs";
const STORE: &str = "crates/ash-sim/src/world/store.rs";
const DRAWS: &str = "crates/ash-sim/src/world/draws.rs";

/// What the world holds outside its store (ADR 0008, clause 2). The command
/// log is a list of `Action`, so a log under another name is refused too. A
/// later saved field that needs one of these names amends this list.
const NOT_IN_THE_STORE: &[&str] = &[
    "Seed",
    "seed",
    "Draws",
    "draws_of",
    "PerceivedChange",
    "perceived_changes",
    "ChangeCount",
    "command_log",
    "Action",
];

pub fn check(root: &Path) -> io::Result<Vec<Violation>> {
    let src = root.join(SIM_SRC);
    if !src.is_dir() {
        return Ok(Vec::new());
    }
    let mut violations = Vec::new();
    let mut report = |path: &Path, messages: Vec<String>| {
        violations.extend(messages.into_iter().map(|message| Violation {
            path: relative(root, path),
            message,
        }));
    };
    for file in repository_files(&src, &|name| name.ends_with(".rs") && name != "tests.rs")? {
        if relative(root, &file) != Path::new(WORLD) {
            report(&file, world_problems(&code_of(root, &file)?));
        }
    }
    // No existence check: a renamed store or handle file stops the run, it
    // does not escape its rule.
    let store = root.join(STORE);
    report(&store, store_problems(&code_of(root, &store)?));
    let draws = root.join(DRAWS);
    report(&draws, draw_problems(&code_of(root, &draws)?));
    Ok(violations)
}

fn world_problems(code: &str) -> Vec<String> {
    let mut problems = Vec::new();
    if names(code, "World") {
        problems.push("names `World`: a rule reaches no world (ADR 0008, clause 4)".into());
    }
    if imports_all_of(code, "world") {
        problems.push("imports `world::*`: a rule reaches no world (ADR 0008, clause 4)".into());
    }
    problems
}

fn store_problems(code: &str) -> Vec<String> {
    let mut problems: Vec<String> = NOT_IN_THE_STORE
        .iter()
        .filter(|name| names(code, name))
        .map(|name| {
            format!("names `{name}`: the store holds nothing of the world (ADR 0008, clause 4)")
        })
        .collect();
    if imports_all_of(code, "super") {
        problems.push(
            "imports `super::*`: the store holds nothing of the world (ADR 0008, clause 4)".into(),
        );
    }
    problems
}

/// `Draws::next` consumes the index of the one draw it makes. Another call
/// of `draw(` could read a draw ahead, without consuming its index.
fn draw_problems(code: &str) -> Vec<String> {
    let calls: Vec<usize> = identifiers(code)
        .filter(|&(_, end, name)| name == "draw" && followed_by(&code[end..], &["("]))
        .map(|(start, ..)| start)
        .collect();
    match calls.as_slice() {
        [only] if enclosing_function(code, *only) == Some("next") => Vec::new(),
        [_] => vec!["calls `draw(` outside `Draws::next`, which consumes its index".into()],
        _ => vec![format!(
            "calls `draw(` {} times: only `Draws::next` draws, once, and consumes its index",
            calls.len()
        )],
    }
}

fn code_of(root: &Path, path: &Path) -> io::Result<String> {
    Ok(without_line_comments(&read_file(root, path)?))
}

/// Also drops `///` and `//!`: a doc comment names the world without
/// reaching it.
fn without_line_comments(source: &str) -> String {
    source
        .lines()
        .map(|line| line.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

fn names(code: &str, name: &str) -> bool {
    identifiers(code).any(|(.., identifier)| identifier == name)
}

/// A glob import of `module`, such as `use crate::world::*;`, whatever the
/// whitespace.
fn imports_all_of(code: &str, module: &str) -> bool {
    identifiers(code)
        .any(|(_, end, name)| name == module && followed_by(&code[end..], &["::", "*"]))
}

/// Each whole identifier of `code`, with its start and end offsets.
fn identifiers(code: &str) -> impl Iterator<Item = (usize, usize, &str)> {
    let is_part = |c: char| c.is_alphanumeric() || c == '_';
    code.char_indices()
        .filter(move |&(start, c)| {
            is_part(c) && !code[..start].chars().next_back().is_some_and(is_part)
        })
        .map(move |(start, _)| {
            let end = code[start..]
                .find(|c: char| !is_part(c))
                .map_or(code.len(), |length| start + length);
            (start, end, &code[start..end])
        })
}

/// Whether `rest` starts with `tokens`, in order, whitespace allowed between.
fn followed_by(rest: &str, tokens: &[&str]) -> bool {
    let mut rest = rest;
    for token in tokens {
        match rest.trim_start().strip_prefix(token) {
            Some(after) => rest = after,
            None => return false,
        }
    }
    true
}

/// The name of the last `fn` declared before `offset`.
fn enclosing_function(code: &str, offset: usize) -> Option<&str> {
    let mut found = identifiers(code).take_while(|&(start, ..)| start < offset);
    let mut name = None;
    while let Some((.., identifier)) = found.next() {
        if identifier == "fn" {
            name = found.next().map(|(.., next)| next);
        }
    }
    name
}

#[cfg(test)]
mod tests;
