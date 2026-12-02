//! Instruction files are loaded into every agent context, so their size is capped.

use std::io;
use std::path::Path;

use super::{Violation, markdown_files, read_file, relative, repository_files};

const ROOT_CLAUDE_MD_CAP: usize = 150;
const RULE_FILE_CAP: usize = 100;
const OTHER_CLAUDE_MD_CAP: usize = 80;

const INSTRUCTION_FILE_NAMES: &[&str] = &["CLAUDE.md", "CLAUDE.local.md"];

pub fn check(root: &Path) -> io::Result<Vec<Violation>> {
    let mut violations = Vec::new();

    let root_claude_md = root.join("CLAUDE.md");
    if root_claude_md.is_file() {
        check_file(root, &root_claude_md, ROOT_CLAUDE_MD_CAP, &mut violations)?;
    } else {
        violations.push(Violation {
            path: "CLAUDE.md".into(),
            message: "missing".into(),
        });
    }

    for rule in markdown_files(&root.join(".claude/rules"))? {
        check_file(root, &rule, RULE_FILE_CAP, &mut violations)?;
    }

    for other in repository_files(root, &|name| INSTRUCTION_FILE_NAMES.contains(&name))? {
        if other != root_claude_md {
            check_file(root, &other, OTHER_CLAUDE_MD_CAP, &mut violations)?;
        }
    }

    Ok(violations)
}

fn check_file(
    root: &Path,
    path: &Path,
    cap: usize,
    violations: &mut Vec<Violation>,
) -> io::Result<()> {
    let count = read_file(root, path)?.lines().count();
    if count > cap {
        violations.push(Violation {
            path: relative(root, path),
            message: format!("{count} lines, cap is {cap}"),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests;
