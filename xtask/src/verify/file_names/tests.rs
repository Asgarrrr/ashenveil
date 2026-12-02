use std::path::PathBuf;

use super::super::test_repo::TestRepo;
use super::*;

#[test]
fn catch_all_file_name_fails() {
    let repo = TestRepo::new();
    repo.write("crates/ash-sim/src/scheduler.rs", "");
    repo.write("crates/ash-sim/src/utils.rs", "");
    let paths: Vec<PathBuf> = check(repo.root())
        .unwrap()
        .into_iter()
        .map(|violation| violation.path)
        .collect();
    assert_eq!(paths, [PathBuf::from("crates/ash-sim/src/utils.rs")]);
}
