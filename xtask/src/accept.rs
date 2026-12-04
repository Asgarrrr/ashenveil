//! `cargo xtask accept <test>`: runs one named acceptance test (methodology,
//! section 9: the proof of a slice).
//!
//! An acceptance test is either an integration-test target, named after its
//! file (`walk` is `crates/<crate>/tests/walk.rs`), or a Node test of the web
//! client (`web_model` is `web/tests/web_model.test.js`). The name must match
//! exactly one of them across the repository, and only that test runs.
//!
//! The `web` step of `cargo xtask verify` runs every Node test the same way.

use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

use serde_json::Value;

use crate::play;
use crate::verify::toolchain::{cargo, unexpected_metadata, workspace_metadata};

pub fn run(root: &Path, test: &str) -> ExitCode {
    let accepted = resolve(root, test).and_then(|acceptance| {
        if let Acceptance::Web { .. } = acceptance {
            play::build_client(root)?;
        }
        execute(&mut acceptance.command(root), &acceptance)
    });
    match accepted {
        Ok(()) => {
            println!("accept: ok");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("accept: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The `web` step of `cargo xtask verify`: builds the client, then runs every
/// Node test file of `web/tests/`, as `accept` runs one.
pub fn web_tests(root: &Path) -> Result<(), String> {
    play::build_client(root)?;
    run_web_tests(root)
}

/// Runs each `web/tests/*.test.js`, even after a failure, so one run
/// reports all of them.
fn run_web_tests(root: &Path) -> Result<(), String> {
    let dir = root.join("web/tests");
    let entries = std::fs::read_dir(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("{}: {error}", dir.display()))?;
        if let Some(name) = entry.file_name().to_str()
            && name.ends_with(".test.js")
        {
            files.push(format!("web/tests/{name}"));
        }
    }
    if files.is_empty() {
        // Like `ran no test`: a step that runs nothing proves nothing.
        return Err("no web test found under web/tests".to_owned());
    }
    files.sort();
    let failures: Vec<String> = files
        .into_iter()
        .filter_map(|file| {
            let acceptance = Acceptance::Web { file };
            execute(&mut acceptance.command(root), &acceptance).err()
        })
        .collect();
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("; "))
    }
}

/// Where the acceptance test of a name lives.
enum Acceptance {
    /// The integration-test target `test` of a workspace package.
    Cargo { package: String, test: String },
    /// A Node test of the web client, relative to the repository root. It
    /// imports the built client.
    Web { file: String },
}

impl Acceptance {
    fn command(&self, root: &Path) -> Command {
        let mut command = match self {
            Self::Cargo { package, test } => {
                let mut command = Command::new(cargo());
                command.args(["test", "--package", package, "--test", test]);
                command
            }
            Self::Web { file } => {
                let mut command = Command::new("node");
                command.args(["--test", "--test-reporter=tap", file]);
                command
            }
        };
        command.current_dir(root).stderr(Stdio::inherit());
        command
    }

    /// True when `stdout` counts at least one passed test.
    fn ran_a_test(&self, stdout: &str) -> bool {
        match self {
            Self::Cargo { .. } => ran_a_cargo_test(stdout),
            Self::Web { file } => ran_a_node_test(stdout, file),
        }
    }
}

/// Prints and runs `command`; an error unless it succeeds and runs at least
/// one test. An empty or all-ignored target would otherwise prove nothing.
fn execute(command: &mut Command, acceptance: &Acceptance) -> Result<(), String> {
    let shown: Vec<_> = std::iter::once(command.get_program())
        .chain(command.get_args())
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let shown = shown.join(" ");
    println!("accept: {shown}");
    let output = command
        .stdout(Stdio::piped())
        .output()
        .map_err(|error| format!("cannot run {shown}: {error}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    print!("{stdout}");
    if !output.status.success() {
        Err(format!("failed: {shown} ({})", output.status))
    } else if !acceptance.ran_a_test(&stdout) {
        Err(format!("ran no test: {shown}"))
    } else {
        Ok(())
    }
}

/// True when a libtest summary line, such as
/// `test result: ok. 3 passed; 0 failed; ...`, counts a passed test.
fn ran_a_cargo_test(stdout: &str) -> bool {
    stdout
        .lines()
        .filter_map(|line| line.strip_prefix("test result: "))
        .any(|summary| {
            let words: Vec<&str> = summary.split_whitespace().collect();
            words
                .windows(2)
                .any(|pair| pair[1] == "passed;" && pair[0] != "0")
        })
}

/// True when the TAP output of `node --test <file>` fails no test and has a
/// passed test that was not skipped. A suite does not count, and neither
/// does `file` itself: Node reports a file that declares no test as one
/// passed test of its name.
fn ran_a_node_test(stdout: &str, file: &str) -> bool {
    let mut passed = None;
    let mut counted = false;
    for line in stdout.lines().map(str::trim) {
        if let Some(result) = line.strip_prefix("ok ") {
            passed = result.split_once(" - ").and_then(|(_, rest)| {
                // Node escapes a `#` in a test name, so the first ` # `
                // starts the directive.
                match rest.split_once(" # ") {
                    Some((_, directive)) if skips(directive) => None,
                    Some((name, _)) => Some(name),
                    None => Some(rest),
                }
            });
        } else if line.starts_with("not ok ") {
            passed = None;
        } else if line == "type: 'test'" && passed.is_some_and(|name| name != file) {
            counted = true;
        } else if line.starts_with("# fail ") && line != "# fail 0" {
            return false;
        }
    }
    counted
}

/// True for a TAP `SKIP` or `TODO` directive, with or without a reason.
fn skips(directive: &str) -> bool {
    directive
        .split_whitespace()
        .next()
        .is_some_and(|word| word.eq_ignore_ascii_case("skip") || word.eq_ignore_ascii_case("todo"))
}

/// The acceptance test `test` names, or why there is none.
fn resolve(root: &Path, test: &str) -> Result<Acceptance, String> {
    let metadata = workspace_metadata(root).map_err(|error| error.to_string())?;
    let packages = metadata["packages"]
        .as_array()
        .ok_or_else(|| unexpected_metadata().to_string())?;
    let mut owners: Vec<Acceptance> = packages
        .iter()
        .filter(|package| has_test_target(package, test))
        .filter_map(|package| package["name"].as_str())
        .map(|package| Acceptance::Cargo {
            package: package.to_owned(),
            test: test.to_owned(),
        })
        .collect();
    let web = format!("web/tests/{test}.test.js");
    if root.join(&web).is_file() {
        owners.push(Acceptance::Web { file: web });
    }
    match owners.len() {
        0 => Err(format!(
            "no acceptance test named `{test}`: expected `crates/<crate>/tests/{test}.rs` \
             or `web/tests/{test}.test.js`"
        )),
        1 => Ok(owners.remove(0)),
        _ => {
            let places: Vec<&str> = owners
                .iter()
                .map(|owner| match owner {
                    Acceptance::Cargo { package, .. } => package.as_str(),
                    Acceptance::Web { file } => file.as_str(),
                })
                .collect();
            Err(format!(
                "`{test}` names an acceptance test in several places: {}",
                places.join(", ")
            ))
        }
    }
}

fn has_test_target(package: &Value, test: &str) -> bool {
    package["targets"].as_array().is_some_and(|targets| {
        targets.iter().any(|target| {
            target["name"] == test
                && target["kind"]
                    .as_array()
                    .is_some_and(|kinds| kinds.iter().any(|kind| kind == "test"))
        })
    })
}

#[cfg(test)]
mod tests;
