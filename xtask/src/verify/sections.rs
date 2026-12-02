//! Specs and ADRs must keep the sections of their template, so that agents and
//! reviewers find the same information in the same place.

use std::io;
use std::path::Path;

use super::{Violation, markdown_files, read_file, relative};

/// Must match the `## ` headings of `docs/templates/adr.md`.
const ADR_SECTIONS: &[&str] = &[
    "Status",
    "Context",
    "Decision",
    "Alternatives considered",
    "Consequences",
];

/// Must match the `## ` headings of `docs/templates/spec.md`.
const SPEC_SECTIONS: &[&str] = &[
    "Status",
    "Context",
    "References",
    "Simplest alternative",
    "Multiplayer impact",
    "Slices",
    "Glossary proposals",
    "Proposed amendments",
];

pub fn check(root: &Path) -> io::Result<Vec<Violation>> {
    let mut violations = Vec::new();
    for (dir, required) in [("docs/adr", ADR_SECTIONS), ("docs/specs", SPEC_SECTIONS)] {
        for path in markdown_files(&root.join(dir))? {
            let content = read_file(root, &path)?;
            for section in missing_sections(&content, required) {
                violations.push(Violation {
                    path: relative(root, &path),
                    message: format!("missing section `## {section}`"),
                });
            }
        }
    }
    Ok(violations)
}

fn missing_sections<'a>(content: &str, required: &[&'a str]) -> Vec<&'a str> {
    let headings = headings(content);
    required
        .iter()
        .copied()
        .filter(|section| !headings.contains(section))
        .collect()
}

/// Level-2 ATX headings as rendered, outside code fences and HTML comments.
fn headings(content: &str) -> Vec<&str> {
    let mut fence: Option<(char, usize)> = None;
    let mut in_comment = false;
    let mut headings = Vec::new();
    for line in content.lines() {
        if in_comment {
            in_comment = !line.contains("-->");
            continue;
        }
        let Some(line) = strip_indent(line) else {
            continue;
        };
        if let Some((marker, len)) = fence {
            if fence_marker(line).is_some_and(|(m, l)| {
                m == marker && l >= len && line.trim_start_matches(m).trim().is_empty()
            }) {
                fence = None;
            }
        } else if let Some(marker) = fence_marker(line) {
            fence = Some(marker);
        } else if line.starts_with("<!--") {
            // `<!-->` and `<!--->` close themselves: the end marker may overlap the start.
            in_comment = !line.contains("-->");
        } else if let Some(heading) = level_two_heading(line) {
            headings.push(heading);
        }
    }
    headings
}

/// Up to three leading spaces are allowed; four make an indented code block.
fn strip_indent(line: &str) -> Option<&str> {
    let stripped = line.trim_start_matches(' ');
    (line.len() - stripped.len() <= 3).then_some(stripped)
}

fn fence_marker(line: &str) -> Option<(char, usize)> {
    let marker = line.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let len = line.chars().take_while(|c| *c == marker).count();
    // A backtick in a backtick fence's info string makes the line inline code, not a fence.
    let info_ok = marker != '`' || !line[len..].contains('`');
    (len >= 3 && info_ok).then_some((marker, len))
}

fn level_two_heading(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("##")?;
    if !(rest.is_empty() || rest.starts_with([' ', '\t'])) {
        return None;
    }
    let text = rest.trim();
    let without_closing = text.trim_end_matches('#');
    if without_closing.is_empty() || without_closing.ends_with([' ', '\t']) {
        return Some(without_closing.trim_end());
    }
    Some(text)
}

#[cfg(test)]
mod tests;
