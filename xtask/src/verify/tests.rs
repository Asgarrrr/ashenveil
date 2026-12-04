use super::test_repo::{TestRepo, lines, repository_root};
use super::*;

#[test]
fn test_repo_starts_empty_even_if_a_stale_directory_exists() {
    let stale = std::env::temp_dir().join(format!("xtask-test-stale-{}", std::process::id()));
    std::fs::create_dir_all(&stale).unwrap();
    std::fs::write(stale.join("CLAUDE.md"), "stale").unwrap();
    let repo = TestRepo::at(stale);
    assert!(!repo.root().join("CLAUDE.md").exists());
}

#[test]
fn real_repository_passes() {
    assert_eq!(verify(repository_root()).unwrap(), Vec::new());
}

#[test]
fn claude_md_over_cap_and_adr_without_decision_both_fail() {
    let repo = TestRepo::new();
    repo.write("CLAUDE.md", &lines(151));
    repo.write(
        "docs/adr/0001-example.md",
        "# 0001\n## Status\n## Context\n## Alternatives considered\n## Consequences\n",
    );
    let paths: Vec<PathBuf> = verify(repo.root())
        .unwrap()
        .into_iter()
        .map(|violation| violation.path)
        .collect();
    assert_eq!(
        paths,
        [
            PathBuf::from("CLAUDE.md"),
            PathBuf::from("docs/adr/0001-example.md")
        ]
    );
}

#[test]
fn module_directory_named_target_is_checked() {
    let repo = TestRepo::new();
    repo.write("CLAUDE.md", &lines(1));
    repo.copy_from_repository("crates/ash-sim/src");
    repo.write("crates/ash-sim/src/target/aim.rs", "extern crate std;\n");
    let violations = verify(repo.root()).unwrap();
    assert_eq!(
        violations,
        [Violation {
            path: PathBuf::from("crates/ash-sim/src/target/aim.rs"),
            message: "`extern crate std` in a simulation crate".into(),
        }]
    );
}

#[test]
fn directories_a_build_writes_are_skipped() {
    let repo = TestRepo::new();
    repo.write("Cargo.toml", "");
    repo.write("target/debug/build.rs", "");
    repo.write("web/package.json", "");
    repo.write("web/node_modules/pkg/index.rs", "");
    repo.write("fuzz/Cargo.toml", "");
    repo.write("fuzz/target/debug/build.rs", "");
    repo.write("crates/ash-sim/src/world.rs", "");
    let files = repository_files(repo.root(), &|name| name.ends_with(".rs")).unwrap();
    assert_eq!(files, [repo.root().join("crates/ash-sim/src/world.rs")]);
}
