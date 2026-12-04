//! The checks behind `cargo xtask verify`. `verify` holds the file checks
//! that need no compiler; `dependency_matrix` and `toolchain` call cargo.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

pub mod dependency_matrix;
mod file_names;
mod line_caps;
pub mod lint_inheritance;
mod rule_reach;
mod sections;
mod sim_purity;
pub mod toolchain;

const GIT_DIR: &str = ".git";

/// Build output and installed dependencies, never written by us. Each is
/// skipped only beside the manifest whose tool writes it: `.gitignore`
/// anchors them the same way, and a module directory named `target` (say
/// `src/target/`) is source.
const BUILD_DIRS: &[(&str, &str)] = &[("target", "Cargo.toml"), ("node_modules", "package.json")];

#[derive(Debug, PartialEq, Eq)]
pub struct Violation {
    /// Path relative to the repository root.
    pub path: PathBuf,
    pub message: String,
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.message)
    }
}

pub fn verify(root: &Path) -> io::Result<Vec<Violation>> {
    let mut violations = line_caps::check(root)?;
    violations.extend(sections::check(root)?);
    violations.extend(file_names::check(root)?);
    violations.extend(sim_purity::check(root)?);
    violations.extend(rule_reach::check(root)?);
    Ok(violations)
}

/// Files below `dir` whose name passes `keep`, sorted. A subdirectory holding
/// its own `.git` is another checkout (an agent worktree under
/// `.claude/worktrees/`): it is skipped, like build output.
fn repository_files(dir: &Path, keep: &dyn Fn(&str) -> bool) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for path in read_dir_or_empty(dir)? {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        if path.is_dir() {
            let build_dir = BUILD_DIRS
                .iter()
                .any(|(built, manifest)| name == *built && dir.join(manifest).is_file());
            if name != GIT_DIR && !build_dir && !path.join(GIT_DIR).exists() {
                files.extend(repository_files(&path, keep)?);
            }
        } else if keep(name) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// Markdown files anywhere below `dir`, sorted for stable output.
fn markdown_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for path in read_dir_or_empty(dir)? {
        if path.is_dir() {
            files.extend(markdown_files(&path)?);
        } else if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// Entries of `dir`. A missing directory yields none: it is not created until needed.
fn read_dir_or_empty(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let name_dir =
        |error: io::Error| io::Error::new(error.kind(), format!("{}: {error}", dir.display()));
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(name_dir(error)),
    };
    let mut paths = entries
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<io::Result<Vec<_>>>()
        .map_err(name_dir)?;
    paths.sort();
    Ok(paths)
}

/// Reads a file; the error names it, since a bare I/O error does not.
fn read_file(root: &Path, path: &Path) -> io::Result<String> {
    std::fs::read_to_string(path).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("{}: {error}", relative(root, path).display()),
        )
    })
}

fn relative(root: &Path, path: &Path) -> PathBuf {
    path.strip_prefix(root).unwrap_or(path).to_path_buf()
}

#[cfg(test)]
pub(crate) mod test_repo;

#[cfg(test)]
mod tests;
