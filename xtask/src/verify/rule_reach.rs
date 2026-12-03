//! ADR 0008, clause 4: a rule reads the store and never reaches its world.
//! A compile probe refuses only the names it lists; this check refuses the
//! name `World` in every module a rule can reach, so a new module needs no
//! edit here. Textual: it catches the easy mistake, not code built to hide
//! it, such as a type alias declared in `world.rs`.

use std::io;
use std::path::{Path, PathBuf};

use super::{Violation, read_dir_or_empty, read_file, relative};

const SIM_CRATE: &str = "crates/ash-sim";
const SIM_SRC: &str = "crates/ash-sim/src";
/// The world itself names `World`; every other module of the crate is in
/// reach of a rule, or may become so.
const WORLD: &str = "crates/ash-sim/src/world.rs";
/// In a child of `world`, `super::*` brings `World` into scope unnamed.
const WORLD_CHILDREN: &str = "crates/ash-sim/src/world";
const STORE: &str = "crates/ash-sim/src/world/store.rs";
const STORE_CHILDREN: &str = "crates/ash-sim/src/world/store";
const DRAWS: &str = "crates/ash-sim/src/world/draws.rs";

/// What the world holds outside its store (ADR 0008, clause 2). The command
/// log is a list of `Action`, and a `Choice` or an `Offer` holds one, so a
/// log under another name or type is refused too. A later saved field that
/// needs one of these names amends this list.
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
    "Choice",
    "Offer",
];

pub fn check(root: &Path) -> io::Result<Vec<Violation>> {
    // Deleting the whole crate is a visible change; a lost source file is not.
    if !root.join(SIM_CRATE).is_dir() {
        return Ok(Vec::new());
    }
    let mut violations = Vec::new();
    let mut report = |path: &Path, messages: Vec<String>| {
        violations.extend(messages.into_iter().map(|message| Violation {
            path: relative(root, path),
            message,
        }));
    };
    for file in rust_files(&root.join(SIM_SRC))? {
        let path = relative(root, &file);
        if is_tests(&file) || path == Path::new(WORLD) {
            continue;
        }
        let code = code_of(root, &file)?;
        let mut problems = world_problems(&code);
        if path.starts_with(WORLD_CHILDREN) && imports_all_of(&code, "super") {
            problems.push(
                "imports `super::*` under `world/`: a child of `world` imports each item \
                 by name (spec 0006 S3)"
                    .into(),
            );
        }
        report(&file, problems);
    }
    // No existence check: a missing store or handle file fails the label
    // `files` with an I/O error that names it; it escapes no rule. Without
    // `src`, that error names `world/store.rs`.
    let mut store_files = vec![root.join(STORE)];
    store_files.extend(
        rust_files(&root.join(STORE_CHILDREN))?
            .into_iter()
            .filter(|file| !is_tests(file)),
    );
    for file in store_files {
        report(&file, store_problems(&code_of(root, &file)?));
    }
    let draws = root.join(DRAWS);
    report(&draws, draw_problems(&code_of(root, &draws)?));
    Ok(violations)
}

fn world_problems(code: &str) -> Vec<String> {
    let mut problems = Vec::new();
    if names(code, "World") {
        problems.push(
            "names `World`: a rule reaches no world (ADR 0008, clause 4); take `&Store`, \
             or amend spec 0006 S3 if no rule reaches this module"
                .into(),
        );
    }
    if imports_all_of(code, "world") {
        problems.push(
            "imports `world::*`: a rule reaches no world (ADR 0008, clause 4); \
             import each item by name"
                .into(),
        );
    }
    problems
}

fn store_problems(code: &str) -> Vec<String> {
    NOT_IN_THE_STORE
        .iter()
        .filter(|name| names(code, name))
        .map(|name| {
            format!(
                "names `{name}`: the store holds nothing of the world (ADR 0008, clause 4); \
                 remove it, or amend the list of spec 0006 S3 for a saved field that needs it"
            )
        })
        .collect()
}

/// `Draws::next` consumes the index of the one draw it makes. Another call
/// of `draw(` could read a draw ahead, without consuming its index.
fn draw_problems(code: &str) -> Vec<String> {
    let calls: Vec<usize> = identifiers(code)
        .filter(|&(_, end, name)| name == "draw" && followed_by(&code[end..], &["("]))
        .map(|(start, ..)| start)
        .collect();
    match calls.as_slice() {
        [only] if in_draws_next(code, *only) => Vec::new(),
        [] => vec![
            "calls `draw(` nowhere: `Draws::next` draws once and consumes its index; \
             call it there"
                .into(),
        ],
        [_] => vec![
            "calls `draw(` outside `Draws::next`, which consumes its index; \
             draw only in `Draws::next`"
                .into(),
        ],
        _ => vec![format!(
            "calls `draw(` {} times: only `Draws::next` draws, once, and consumes its index; \
             keep that one call",
            calls.len()
        )],
    }
}

/// Every `.rs` file below `dir`, sorted. Not `repository_files`: it skips
/// any directory named `target` or `node_modules`, and a module may take
/// either name.
fn rust_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for path in read_dir_or_empty(dir)? {
        if path.is_dir() {
            files.extend(rust_files(&path)?);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

fn is_tests(file: &Path) -> bool {
    file.file_name().is_some_and(|name| name == "tests.rs")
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

/// A glob import of `module`, such as `use crate::world::*;` or
/// `use crate::world::{self, *};`, whatever the whitespace.
fn imports_all_of(code: &str, module: &str) -> bool {
    identifiers(code).any(|(_, end, name)| {
        name == module && (followed_by(&code[end..], &["::", "*"]) || braced_glob(&code[end..]))
    })
}

/// Whether `rest` starts with `::` and a brace group that holds a `*` of
/// its own: an item of the group, after `{` or `,`. In `{store::*}` and
/// `{store::{*}}` the `*` belongs to `store`.
fn braced_glob(rest: &str) -> bool {
    let Some(group) = rest
        .trim_start()
        .strip_prefix("::")
        .and_then(|after| after.trim_start().strip_prefix('{'))
    else {
        return false;
    };
    let mut depth = 1_usize;
    let mut previous = '{';
    for c in group.chars().filter(|c| !c.is_whitespace()) {
        match c {
            '{' => depth += 1,
            '}' if depth == 1 => return false,
            '}' => depth -= 1,
            '*' if depth == 1 && matches!(previous, '{' | ',') => return true,
            _ => {}
        }
        previous = c;
    }
    false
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

/// Whether `offset` lies in `fn next` of the inherent `impl Draws`.
/// Textual: a `fn next` nested in another function, a free `fn next` placed
/// after the impls, or a `fn next` in an `unsafe impl` after `impl Draws`
/// fools it. It wrongly refuses a header written as a path
/// (`impl crate::world::draws::Draws`) or with a `->` in its generics.
fn in_draws_next(code: &str, offset: usize) -> bool {
    enclosing_function(code, offset) == Some("next")
        && enclosing_impl(code, offset).is_some_and(|header| is_inherent_impl_of(header, "Draws"))
}

/// Whether `header` opens the inherent impl of `self_type`: its first
/// identifier after the optional generics `<...>` is `self_type`. A trait
/// impl starts with its trait, as in `Display for Draws`.
fn is_inherent_impl_of(header: &str, self_type: &str) -> bool {
    let mut rest = header.trim_start();
    if rest.starts_with('<') {
        let mut depth = 0_usize;
        let close = rest.char_indices().find_map(|(at, c)| {
            match c {
                '<' => depth += 1,
                '>' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(at);
                    }
                }
                _ => {}
            }
            None
        });
        let Some(close) = close else {
            return false;
        };
        rest = &rest[close + 1..];
    }
    identifiers(rest)
        .next()
        .is_some_and(|(.., name)| name == self_type)
}

/// The name of the last `fn` declared before `offset`. A `fn` followed by
/// `(` is a pointer type, not a declaration. Textual: it counts no braces,
/// so a `fn next` nested in another function fools it.
fn enclosing_function(code: &str, offset: usize) -> Option<&str> {
    let mut found = identifiers(code).take_while(|&(start, ..)| start < offset);
    let mut name = None;
    while let Some((_, end, identifier)) = found.next() {
        if identifier == "fn" && !followed_by(&code[end..], &["("]) {
            name = found.next().map(|(.., next)| next);
        }
    }
    name
}

/// The header of the last `impl` item before `offset`, up to its `{`. An
/// `impl` that follows neither `}`, `;`, `]`, `{` nor the start of the file
/// is a type, as in `saved: impl Fn(Purpose) -> u64`, not an item.
fn enclosing_impl(code: &str, offset: usize) -> Option<&str> {
    let (_, end, _) = identifiers(code)
        .take_while(|&(start, ..)| start < offset)
        .filter(|&(start, _, name)| {
            name == "impl"
                && code[..start]
                    .trim_end()
                    .chars()
                    .next_back()
                    .is_none_or(|c| matches!(c, '}' | ';' | ']' | '{'))
        })
        .last()?;
    Some(&code[end..code[end..].find('{').map_or(code.len(), |at| end + at)])
}

#[cfg(test)]
mod tests;
