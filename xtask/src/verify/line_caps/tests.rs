use super::super::test_repo::{TestRepo, lines};
use super::*;

fn messages(repo: &TestRepo) -> Vec<String> {
    check(repo.root())
        .unwrap()
        .into_iter()
        .map(|violation| violation.to_string())
        .collect()
}

#[test]
fn files_at_their_cap_pass() {
    let repo = TestRepo::new();
    repo.write("CLAUDE.md", &lines(150));
    repo.write(".claude/rules/sim.md", &lines(100));
    repo.write("crates/ash-core/CLAUDE.md", &lines(80));
    assert_eq!(messages(&repo), Vec::<String>::new());
}

#[test]
fn files_one_line_over_their_cap_fail() {
    let repo = TestRepo::new();
    repo.write("CLAUDE.md", &lines(151));
    repo.write(".claude/rules/sim.md", &lines(101));
    repo.write("crates/ash-core/CLAUDE.md", &lines(81));
    assert_eq!(
        messages(&repo),
        [
            "CLAUDE.md: 151 lines, cap is 150",
            ".claude/rules/sim.md: 101 lines, cap is 100",
            "crates/ash-core/CLAUDE.md: 81 lines, cap is 80",
        ]
    );
}

#[test]
fn every_other_instruction_file_is_capped_at_80() {
    let repo = TestRepo::new();
    repo.write("CLAUDE.md", &lines(1));
    repo.write("CLAUDE.local.md", &lines(81));
    repo.write("web/CLAUDE.md", &lines(81));
    repo.write("crates/ash-sim/src/world/CLAUDE.md", &lines(81));
    repo.write("xtask/CLAUDE.md", &lines(80));
    assert_eq!(
        messages(&repo),
        [
            "CLAUDE.local.md: 81 lines, cap is 80",
            "crates/ash-sim/src/world/CLAUDE.md: 81 lines, cap is 80",
            "web/CLAUDE.md: 81 lines, cap is 80",
        ]
    );
}

#[test]
fn build_output_dependencies_and_nested_worktrees_are_skipped() {
    let repo = TestRepo::new();
    repo.write("CLAUDE.md", &lines(1));
    repo.write("Cargo.toml", "");
    repo.write("target/CLAUDE.md", &lines(81));
    repo.write("web/package.json", "");
    repo.write("web/node_modules/pkg/CLAUDE.md", &lines(81));
    repo.write(".claude/worktrees/t2/.git", "gitdir: elsewhere\n");
    repo.write(".claude/worktrees/t2/CLAUDE.md", &lines(140));
    assert_eq!(messages(&repo), Vec::<String>::new());
}

#[test]
fn nested_rule_file_over_cap_fails() {
    let repo = TestRepo::new();
    repo.write("CLAUDE.md", &lines(1));
    repo.write(".claude/rules/sim/scheduler.md", &lines(101));
    assert_eq!(
        messages(&repo),
        [".claude/rules/sim/scheduler.md: 101 lines, cap is 100"]
    );
}

#[test]
fn unreadable_file_error_names_the_file() {
    let repo = TestRepo::new();
    repo.write("CLAUDE.md", &lines(1));
    let path = repo.root().join(".claude/rules/bad.md");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, [0xff, 0xfe]).unwrap();
    let error = check(repo.root()).unwrap_err();
    assert!(
        error.to_string().contains(".claude/rules/bad.md"),
        "{error}"
    );
}

// Unix permissions are the only portable way to make a directory unreadable.
#[cfg(unix)]
#[test]
fn unreadable_directory_error_names_the_directory() {
    use std::os::unix::fs::PermissionsExt;
    let repo = TestRepo::new();
    repo.write("CLAUDE.md", &lines(1));
    let locked = repo.root().join(".claude/rules/locked");
    std::fs::create_dir_all(&locked).unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    let result = check(repo.root());
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    let error = result.unwrap_err();
    assert!(
        error.to_string().contains(".claude/rules/locked"),
        "{error}"
    );
}

#[test]
fn missing_root_claude_md_fails() {
    let repo = TestRepo::new();
    assert_eq!(messages(&repo), ["CLAUDE.md: missing"]);
}
