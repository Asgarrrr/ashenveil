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
        "Choice",
        "Offer",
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

#[test]
fn world_named_in_the_store_or_the_handle_fails() {
    let repo = sim_source();
    repo.append(STORE, "fn ahead(_: &super::World) {}\n");
    repo.append(DRAWS, "fn ahead(_: &super::World) {}\n");
    assert_eq!(paths(&repo), [PathBuf::from(DRAWS), PathBuf::from(STORE)]);
}

#[test]
fn world_named_in_another_file_named_world_fails() {
    let repo = sim_source();
    repo.write(
        "crates/ash-sim/src/combat/world.rs",
        "use crate::world::World;\n",
    );
    assert_eq!(
        paths(&repo),
        [PathBuf::from("crates/ash-sim/src/combat/world.rs")]
    );
}

#[test]
fn world_named_in_a_module_whose_name_holds_tests_fails() {
    let repo = sim_source();
    repo.write(
        "crates/ash-sim/src/contests.rs",
        "use crate::world::World;\n",
    );
    assert_eq!(
        paths(&repo),
        [PathBuf::from("crates/ash-sim/src/contests.rs")]
    );
}

#[test]
fn world_after_a_division_on_the_same_line_fails() {
    let repo = sim_source();
    repo.append(
        COMBAT,
        "const HALF: u64 = 4 / 2; type Ahead = crate::world::World;\n",
    );
    assert_eq!(paths(&repo), [PathBuf::from(COMBAT)]);
}

#[test]
fn every_module_that_names_the_world_fails() {
    let repo = sim_source();
    repo.append(COMBAT, "fn peek(_: &crate::world::World) {}\n");
    repo.append(
        "crates/ash-sim/src/healing.rs",
        "fn peek(_: &crate::world::World) {}\n",
    );
    assert_eq!(
        paths(&repo),
        [
            PathBuf::from(COMBAT),
            PathBuf::from("crates/ash-sim/src/healing.rs")
        ]
    );
}

#[test]
fn a_handle_that_never_calls_draw_fails() {
    let repo = sim_source();
    repo.replace(
        DRAWS,
        "let value = draw(self.seed, purpose, self.subject, consumed.end);",
        "let value = peek::peek(self.seed, purpose, self.subject, consumed.end);",
    );
    let violations = violations(&repo);
    assert_eq!(violations.len(), 1, "{violations:?}");
    assert_eq!(violations[0].0, PathBuf::from(DRAWS));
    assert!(violations[0].1.contains("nowhere"), "{violations:?}");
}

#[test]
fn verify_reports_a_rule_that_names_the_world() {
    let repo = sim_source();
    repo.copy_from_repository("CLAUDE.md");
    repo.append(COMBAT, "fn peek(_: &crate::world::World) {}\n");
    let paths: Vec<PathBuf> = super::super::verify(repo.root())
        .unwrap()
        .into_iter()
        .map(|violation| violation.path)
        .collect();
    assert_eq!(paths, [PathBuf::from(COMBAT)]);
}

#[test]
fn braced_glob_import_of_the_world_in_a_rule_module_fails() {
    let repo = sim_source();
    repo.append(COMBAT, "use crate::world::{self, *};\n");
    let violations = violations(&repo);
    assert_eq!(violations.len(), 1, "{violations:?}");
    assert_eq!(violations[0].0, PathBuf::from(COMBAT));
    assert!(violations[0].1.contains("`world::*`"), "{violations:?}");
}

#[test]
fn braced_glob_import_of_super_in_the_store_fails() {
    let repo = sim_source();
    repo.append(STORE, "use super::{draws, *};\n");
    let violations = violations(&repo);
    assert_eq!(violations.len(), 1, "{violations:?}");
    assert_eq!(violations[0].0, PathBuf::from(STORE));
    assert!(violations[0].1.contains("`super::*`"), "{violations:?}");
}

#[test]
fn braced_import_without_a_glob_passes() {
    let repo = sim_source();
    repo.append(STORE, "use super::{draws, store};\n");
    repo.append(COMBAT, "use crate::world::{Store, store};\n");
    assert_eq!(violations(&repo), Vec::new());
}

#[test]
fn the_only_draw_in_next_of_another_type_fails() {
    let repo = sim_source();
    repo.replace(
        DRAWS,
        "let value = draw(self.seed, purpose, self.subject, consumed.end);",
        "let value = Peeker.next(self.seed, purpose, self.subject, consumed.end);",
    );
    repo.append(
        DRAWS,
        "struct Peeker;\nimpl Peeker {\n    \
         fn next(&self, seed: u64, purpose: Purpose, subject: EntityId, index: u64) -> u64 {\n        \
         draw(seed, purpose, subject, index)\n    }\n}\n",
    );
    let violations = violations(&repo);
    assert_eq!(violations.len(), 1, "{violations:?}");
    assert_eq!(violations[0].0, PathBuf::from(DRAWS));
    assert!(violations[0].1.contains("`Draws::next`"), "{violations:?}");
}

#[test]
fn a_function_pointer_in_next_before_the_draw_passes() {
    let repo = sim_source();
    repo.replace(
        DRAWS,
        "let value = draw(self.seed,",
        "let _keep: fn(u64) -> u64 = core::convert::identity;\n        \
         let value = draw(self.seed,",
    );
    assert_eq!(violations(&repo), Vec::new());
}

#[test]
fn world_named_in_a_module_named_target_fails() {
    let repo = sim_source();
    repo.write(
        "crates/ash-sim/src/target/aim.rs",
        "use crate::world::World;\n",
    );
    assert_eq!(
        paths(&repo),
        [PathBuf::from("crates/ash-sim/src/target/aim.rs")]
    );
}

#[test]
fn a_crate_without_its_source_is_an_error() {
    let repo = TestRepo::new();
    repo.write("crates/ash-sim/Cargo.toml", "");
    let error = check(repo.root()).unwrap_err();
    assert!(error.to_string().contains("crates/ash-sim/src"), "{error}");
}

#[test]
fn a_missing_store_or_handle_file_is_an_error_that_names_it() {
    for file in [STORE, DRAWS] {
        let repo = sim_source();
        std::fs::remove_file(repo.root().join(file)).unwrap();
        let error = check(repo.root()).unwrap_err();
        assert!(error.to_string().contains(file), "{file}: {error}");
    }
}

#[test]
fn glob_import_of_super_in_a_child_of_the_world_fails() {
    let repo = sim_source();
    repo.append(DRAWS, "use super::*;\n");
    let violations = violations(&repo);
    assert_eq!(violations.len(), 1, "{violations:?}");
    assert_eq!(violations[0].0, PathBuf::from(DRAWS));
    assert!(violations[0].1.contains("`super::*`"), "{violations:?}");
}

#[test]
fn a_name_of_the_world_in_a_module_of_the_store_fails() {
    let repo = sim_source();
    let history = "crates/ash-sim/src/world/store/history.rs";
    repo.write(
        history,
        "pub(super) struct History(Vec<crate::action::Action>);\n",
    );
    let violations = violations(&repo);
    assert_eq!(violations.len(), 1, "{violations:?}");
    assert_eq!(violations[0].0, PathBuf::from(history));
    assert!(violations[0].1.contains("`Action`"), "{violations:?}");
}

#[test]
fn a_name_of_the_world_in_the_tests_of_the_store_passes() {
    let repo = sim_source();
    repo.write(
        "crates/ash-sim/src/world/store/tests.rs",
        "fn probe(_: crate::action::Action) {}\n",
    );
    assert_eq!(violations(&repo), Vec::new());
}

#[test]
fn a_log_of_choices_in_the_store_fails() {
    let repo = sim_source();
    repo.replace(
        STORE,
        "    pub(super) strangers: Vec<Stranger>,\n",
        "    pub(super) strangers: Vec<Stranger>,\n    \
         pub(super) commands: Vec<crate::controller::Choice>,\n",
    );
    let violations = violations(&repo);
    assert_eq!(violations.len(), 1, "{violations:?}");
    assert_eq!(violations[0].0, PathBuf::from(STORE));
    assert!(violations[0].1.contains("`Choice`"), "{violations:?}");
}

/// Moves the one `draw(` of `Draws::next` into `fn next` of `impl_header`.
fn draw_moved_to_next_of(impl_header: &str) -> TestRepo {
    let repo = sim_source();
    repo.replace(
        DRAWS,
        "let value = draw(self.seed, purpose, self.subject, consumed.end);",
        "let value = Peeker::next(self.seed, purpose, self.subject, consumed.end);",
    );
    repo.append(
        DRAWS,
        &format!(
            "struct Peeker;\n{impl_header} {{\n    \
             fn next(seed: u64, purpose: Purpose, subject: EntityId, index: u64) -> u64 {{\n        \
             draw(seed, purpose, subject, index)\n    }}\n}}\n"
        ),
    );
    repo
}

#[test]
fn the_only_draw_in_next_of_an_impl_for_another_type_fails() {
    let repo = draw_moved_to_next_of("impl From<Draws> for Peeker");
    let violations = violations(&repo);
    assert_eq!(violations.len(), 1, "{violations:?}");
    assert_eq!(violations[0].0, PathBuf::from(DRAWS));
    assert!(violations[0].1.contains("`Draws::next`"), "{violations:?}");
}

#[test]
fn the_only_draw_in_next_of_a_trait_impl_for_draws_fails() {
    let repo = draw_moved_to_next_of("impl core::fmt::Display for Draws");
    let violations = violations(&repo);
    assert_eq!(violations.len(), 1, "{violations:?}");
    assert_eq!(violations[0].0, PathBuf::from(DRAWS));
    assert!(violations[0].1.contains("`Draws::next`"), "{violations:?}");
}

#[test]
fn a_generic_or_bounded_inherent_impl_of_draws_passes() {
    for header in [
        "impl<'a> Draws {",
        "impl<T: Into<U>, U> Draws {",
        "impl Draws\nwhere\n    Draws: Sized,\n{",
    ] {
        let repo = sim_source();
        repo.replace(DRAWS, "impl Draws {", header);
        assert_eq!(violations(&repo), Vec::new(), "{header}");
    }
}

#[test]
fn a_glob_after_a_nested_group_in_a_braced_import_fails() {
    let repo = sim_source();
    repo.append(COMBAT, "use crate::world::{store::{self}, *};\n");
    let violations = violations(&repo);
    assert_eq!(violations.len(), 1, "{violations:?}");
    assert!(violations[0].1.contains("`world::*`"), "{violations:?}");
}

#[test]
fn a_glob_first_in_a_braced_import_fails() {
    for import in [
        "use crate::world::{*};\n",
        "use crate::world::{ *, self };\n",
    ] {
        let repo = sim_source();
        repo.append(COMBAT, import);
        let violations = violations(&repo);
        assert_eq!(violations.len(), 1, "{import}: {violations:?}");
        assert!(violations[0].1.contains("`world::*`"), "{violations:?}");
    }
}

#[test]
fn a_glob_of_a_child_module_in_a_braced_import_passes() {
    let repo = sim_source();
    repo.append(
        COMBAT,
        "use crate::world::{store::*, Store};\nuse crate::world::{store::{*}};\n",
    );
    assert_eq!(violations(&repo), Vec::new());
}

#[test]
fn a_path_that_only_starts_with_the_text_of_world_passes() {
    let repo = sim_source();
    repo.write("crates/ash-sim/src/world_view.rs", "use super::*;\n");
    repo.write(
        "crates/ash-sim/src/world/storehouse.rs",
        "pub(super) struct Shelf(crate::action::Action);\n",
    );
    assert_eq!(violations(&repo), Vec::new());
}
