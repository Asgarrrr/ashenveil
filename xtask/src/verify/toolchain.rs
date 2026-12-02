//! The `verify` steps that run the Rust toolchain: fmt, clippy, tests and
//! cargo-deny, plus the `cargo metadata` call shared by the manifest checks.
//! The lint guardrails live in the workspace manifests and the crate roots;
//! its tests prove that the clippy step enforces them.

use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::Value;

pub struct Step {
    pub name: &'static str,
    args: &'static [&'static str],
    /// How to install the cargo plugin behind this step, when rustup does not.
    install: Option<&'static str>,
}

pub const STEPS: &[Step] = &[
    Step {
        name: "fmt",
        args: &["fmt", "--all", "--check"],
        install: None,
    },
    Step {
        name: "clippy",
        args: &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
        install: None,
    },
    Step {
        name: "test",
        // Without it cargo stops at the first failing target and hides the rest.
        args: &["test", "--workspace", "--no-fail-fast"],
        install: None,
    },
    Step {
        name: "cargo-deny",
        args: &["deny", "check"],
        install: Some("cargo install --locked cargo-deny@0.20.2"),
    },
];

impl Step {
    /// Runs the step in `root`, output streamed. A missing plugin fails the
    /// step: skipping it would silently drop a guardrail.
    pub fn run(&self, root: &Path) -> bool {
        if let Some(install) = self.install
            && let Err(message) = require_subcommand(self.args[0], install)
        {
            println!("verify: cargo {}", self.args.join(" "));
            eprintln!("verify: {message}");
            return false;
        }
        run_cargo(root, self.args)
    }

    #[cfg(test)]
    fn command(&self, root: &Path) -> Command {
        let mut command = Command::new(cargo());
        command.args(self.args).current_dir(root);
        command
    }
}

/// Runs cargo with `args` in `root`, output streamed; true on success.
pub fn run_cargo(root: &Path, args: &[&str]) -> bool {
    println!("verify: cargo {}", args.join(" "));
    match Command::new(cargo()).args(args).current_dir(root).status() {
        Ok(status) => status.success(),
        Err(error) => {
            eprintln!("verify: cannot run cargo: {error}");
            false
        }
    }
}

/// The cargo that runs xtask, so every step uses the pinned toolchain.
pub fn cargo() -> OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into())
}

/// Workspace members with their declared dependencies. `--no-deps` skips
/// resolving the graph: no network, no lockfile change.
pub fn workspace_metadata(root: &Path) -> io::Result<Value> {
    let output = Command::new(cargo())
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--manifest-path",
        ])
        .arg(root.join("Cargo.toml"))
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    serde_json::from_slice(&output.stdout).map_err(io::Error::other)
}

pub fn unexpected_metadata() -> io::Error {
    io::Error::other("unexpected `cargo metadata` output")
}

fn require_subcommand(subcommand: &str, install: &str) -> Result<(), String> {
    let found = Command::new(cargo())
        .args([subcommand, "--version"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    if found {
        Ok(())
    } else {
        Err(format!(
            "`cargo {subcommand}` is not installed. Install it with `{install}`."
        ))
    }
}

#[cfg(test)]
mod tests;
