use std::path::PathBuf;

use super::super::test_repo::{repository_root, scratch_workspace};
use super::*;

#[test]
fn real_workspace_inherits_workspace_lints() {
    assert_eq!(check(repository_root()).unwrap(), Vec::new());
}

#[test]
fn crate_without_workspace_lints_fails() {
    let repo = scratch_workspace();
    repo.replace(
        "crates/ash-sim/Cargo.toml",
        "[lints]\nworkspace = true\n",
        "",
    );
    let paths: Vec<PathBuf> = check(repo.root())
        .unwrap()
        .into_iter()
        .map(|violation| violation.path)
        .collect();
    assert_eq!(paths, [PathBuf::from("crates/ash-sim/Cargo.toml")]);
}
