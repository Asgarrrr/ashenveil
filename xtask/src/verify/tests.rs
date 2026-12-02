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
