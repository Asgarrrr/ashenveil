use std::path::PathBuf;

use super::super::test_repo::{TestRepo, repository_root};
use super::*;

const WORKSPACE: &str = "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\"]\n";

fn add_crate(repo: &TestRepo, name: &str, dependencies: &str) {
    repo.write(
        &format!("crates/{name}/Cargo.toml"),
        &format!(
            "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n\
                 [dependencies]\n{dependencies}"
        ),
    );
    repo.write(&format!("crates/{name}/src/lib.rs"), "");
}

fn violations(repo: &TestRepo) -> Vec<(PathBuf, String)> {
    check(repo.root())
        .unwrap()
        .into_iter()
        .map(|violation| (violation.path, violation.message))
        .collect()
}

#[test]
fn real_workspace_matches_the_matrix() {
    assert_eq!(check(repository_root()).unwrap(), Vec::new());
}

#[test]
fn forbidden_edge_fails() {
    let repo = TestRepo::new();
    repo.write("Cargo.toml", WORKSPACE);
    add_crate(&repo, "ash-core", "ash-sim = { path = \"../ash-sim\" }\n");
    add_crate(&repo, "ash-sim", "ash-core = { path = \"../ash-core\" }\n");
    assert_eq!(
        violations(&repo),
        [(
            PathBuf::from("crates/ash-core/Cargo.toml"),
            "`ash-core` -> `ash-sim` is not in the dependency matrix".to_owned()
        )]
    );
}

#[test]
fn crate_missing_from_the_matrix_fails() {
    let repo = TestRepo::new();
    repo.write("Cargo.toml", WORKSPACE);
    add_crate(&repo, "ash-core", "");
    add_crate(&repo, "ash-unlisted", "");
    assert_eq!(
        violations(&repo),
        [(
            PathBuf::from("crates/ash-unlisted/Cargo.toml"),
            "`ash-unlisted` is not in the dependency matrix".to_owned()
        )]
    );
}
