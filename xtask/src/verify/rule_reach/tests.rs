use std::path::PathBuf;

use super::super::test_repo::{TestRepo, repository_root};
use super::*;

const COMBAT: &str = "crates/ash-sim/src/combat.rs";
const STORE: &str = "crates/ash-sim/src/world/store.rs";
const DRAWS: &str = "crates/ash-sim/src/world/draws.rs";

fn sim_source() -> TestRepo {
    let repo = TestRepo::new();
    repo.copy_from_repository("crates/ash-sim/src");
    repo
}

fn violations(repo: &TestRepo) -> Vec<(PathBuf, String)> {
    check(repo.root())
        .unwrap()
        .into_iter()
        .map(|violation| (violation.path, violation.message))
        .collect()
}

fn paths(repo: &TestRepo) -> Vec<PathBuf> {
    violations(repo).into_iter().map(|(path, _)| path).collect()
}

#[test]
fn real_repository_passes() {
    assert_eq!(check(repository_root()).unwrap(), Vec::new());
}

#[test]
fn world_named_in_a_rule_module_fails_with_its_path() {
    let repo = sim_source();
    repo.append(COMBAT, "fn peek(_: &crate::world::World) {}\n");
    let violations = violations(&repo);
    assert_eq!(violations.len(), 1, "{violations:?}");
    assert_eq!(violations[0].0, PathBuf::from(COMBAT));
    assert!(violations[0].1.contains("`World`"), "{violations:?}");
}

#[test]
fn world_named_in_a_new_module_fails() {
    let repo = sim_source();
    repo.write(
        "crates/ash-sim/src/forecast.rs",
        "use crate::world::World;\n",
    );
    assert_eq!(
        paths(&repo),
        [PathBuf::from("crates/ash-sim/src/forecast.rs")]
    );
}

#[test]
fn glob_import_of_the_world_in_a_rule_module_fails() {
    let repo = sim_source();
    repo.append(COMBAT, "use crate::world :: *;\n");
    let violations = violations(&repo);
    assert_eq!(violations.len(), 1, "{violations:?}");
    assert_eq!(violations[0].0, PathBuf::from(COMBAT));
    assert!(violations[0].1.contains("`world::*`"), "{violations:?}");
}

#[test]
fn world_in_a_comment_passes() {
    let repo = sim_source();
    repo.append(
        COMBAT,
        "// the World\n/// the World\nfn f() {} // World::submit\n",
    );
    repo.replace(
        "crates/ash-sim/src/healing.rs",
        "(F6).\n",
        "(F6). The World\n//! the World\n",
    );
    assert_eq!(violations(&repo), Vec::new());
}

#[test]
fn world_in_a_tests_file_passes() {
    let repo = sim_source();
    repo.append(
        "crates/ash-sim/src/combat/tests.rs",
        "fn probe(_: &crate::world::World) {}\nuse crate::world::*;\n",
    );
    assert_eq!(violations(&repo), Vec::new());
}

#[test]
fn world_in_world_rs_passes() {
    let repo = sim_source();
    repo.append(
        "crates/ash-sim/src/world.rs",
        "fn probe(_: &World) {}\nuse crate::world::*;\n",
    );
    assert_eq!(violations(&repo), Vec::new());
}

#[test]
fn world_inside_a_longer_identifier_passes() {
    let repo = sim_source();
    repo.append(
        COMBAT,
        "struct HostedWorld;\nstruct WorldView;\nuse crate::new_world::*;\n",
    );
    assert_eq!(violations(&repo), Vec::new());
}

#[test]
fn each_name_of_the_world_fails_in_the_store() {
    for name in [
        "Seed",
        "seed",
        "Draws",
        "draws_of",
        "PerceivedChange",
        "perceived_changes",
        "ChangeCount",
        "command_log",
        "Action",
    ] {
        let repo = sim_source();
        repo.append(STORE, &format!("fn probe(_: {name}) {{}}\n"));
        let violations = violations(&repo);
        assert_eq!(violations.len(), 1, "{name}: {violations:?}");
        assert_eq!(violations[0].0, PathBuf::from(STORE), "{name}");
        assert!(
            violations[0].1.contains(&format!("`{name}`")),
            "{name}: {violations:?}"
        );
    }
}

#[test]
fn a_longer_identifier_in_the_store_passes() {
    let repo = sim_source();
    repo.append(STORE, "fn probe(_: Actions, _: seeds, _: Draws2) {}\n");
    assert_eq!(violations(&repo), Vec::new());
}

#[test]
fn glob_import_of_super_in_the_store_fails() {
    let repo = sim_source();
    repo.append(STORE, "use super::*;\n");
    let violations = violations(&repo);
    assert_eq!(violations.len(), 1, "{violations:?}");
    assert_eq!(violations[0].0, PathBuf::from(STORE));
    assert!(violations[0].1.contains("`super::*`"), "{violations:?}");
}

#[test]
fn a_second_draw_in_the_handle_fails() {
    let repo = sim_source();
    repo.append(
        DRAWS,
        "impl Draws {\n    fn peek(&self, purpose: Purpose) -> u64 {\n        \
         draw (self.seed, purpose, self.subject, 0)\n    }\n}\n",
    );
    let violations = violations(&repo);
    assert_eq!(violations.len(), 1, "{violations:?}");
    assert_eq!(violations[0].0, PathBuf::from(DRAWS));
    assert!(violations[0].1.contains("`draw(`"), "{violations:?}");
}

#[test]
fn the_only_draw_outside_next_fails() {
    let repo = sim_source();
    repo.replace(
        DRAWS,
        "let value = draw(self.seed, purpose, self.subject, consumed.end);",
        "let value = self.peek(purpose, consumed.end);",
    );
    repo.append(
        DRAWS,
        "impl Draws {\n    fn peek(&self, purpose: Purpose, index: u64) -> u64 {\n        \
         draw(self.seed, purpose, self.subject, index)\n    }\n}\n",
    );
    let violations = violations(&repo);
    assert_eq!(violations.len(), 1, "{violations:?}");
    assert_eq!(violations[0].0, PathBuf::from(DRAWS));
    assert!(violations[0].1.contains("`Draws::next`"), "{violations:?}");
}
