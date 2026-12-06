use super::super::test_repo::{TestRepo, scratch_workspace};
use super::*;

fn step(name: &str) -> &'static Step {
    STEPS.iter().find(|step| step.name == name).unwrap()
}

/// Runs the real clippy step on `repo`; returns success and stderr.
fn clippy(repo: &TestRepo) -> (bool, String) {
    let output = step("clippy")
        .command(repo.root())
        .env("CARGO_TARGET_DIR", repo.root().join("target"))
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    (output.status.success(), stderr)
}

fn assert_clippy_rejects(repo: &TestRepo, expected: &str) {
    let (success, stderr) = clippy(repo);
    assert!(!success && stderr.contains(expected), "{stderr}");
}

/// The end of the help link clippy prints with a lint's first error. The
/// newline keeps `allow_attributes` from matching a longer lint name.
fn clippy_lint(name: &str) -> String {
    format!("index.html#{name}\n")
}

const SIMULATION_CRATES: [&str; 2] = ["ash-core", "ash-sim"];

fn lib_rs(krate: &str) -> String {
    format!("crates/{krate}/src/lib.rs")
}

#[test]
fn clippy_step_passes_on_a_copy_of_the_real_workspace() {
    let (success, stderr) = clippy(&scratch_workspace());
    assert!(success, "{stderr}");
}

#[test]
fn float_arithmetic_is_rejected_in_simulation_crates() {
    for krate in SIMULATION_CRATES {
        let repo = scratch_workspace();
        repo.append(
            &lib_rs(krate),
            "pub fn mean(a: f32, b: f32) -> f32 {\n    (a + b) / 2.0\n}\n",
        );
        assert_clippy_rejects(&repo, &clippy_lint("float_arithmetic"));
    }
}

#[test]
fn std_is_rejected_in_simulation_crates_outside_tests() {
    for krate in SIMULATION_CRATES {
        let repo = scratch_workspace();
        repo.append(
            &lib_rs(krate),
            "pub fn now() -> std::time::Instant {\n    std::time::Instant::now()\n}\n",
        );
        assert_clippy_rejects(&repo, "unlinked crate `std`");
    }
}

#[test]
fn std_is_allowed_in_simulation_crate_tests() {
    let repo = scratch_workspace();
    repo.append(
        &lib_rs("ash-sim"),
        "#[cfg(test)]\nmod tests {\n    #[test]\n    fn clock() {\n        \
             let _ = std::time::Instant::now();\n    }\n}\n",
    );
    let (success, stderr) = clippy(&repo);
    assert!(success, "{stderr}");
}

#[test]
fn integer_arithmetic_is_rejected_in_simulation_crates() {
    for krate in SIMULATION_CRATES {
        let repo = scratch_workspace();
        repo.append(
            &lib_rs(krate),
            "pub fn next(turn: u64) -> u64 {\n    turn + 1\n}\n",
        );
        assert_clippy_rejects(&repo, &clippy_lint("arithmetic_side_effects"));
    }
}

#[test]
fn dynamic_types_are_rejected_in_simulation_crates() {
    let uses = [
        "pub fn read(cell: &core::cell::RefCell<u8>) -> u8 {\n    *cell.borrow()\n}\n",
        "pub fn erase<T: core::any::Any>(_: T) {}\n",
        "pub fn id() -> core::any::TypeId {\n    core::any::TypeId::of::<u8>()\n}\n",
    ];
    for krate in SIMULATION_CRATES {
        for code in uses {
            let repo = scratch_workspace();
            repo.append(&lib_rs(krate), code);
            assert_clippy_rejects(&repo, &clippy_lint("disallowed_types"));
        }
    }
}

#[test]
fn as_conversion_is_rejected() {
    let repo = scratch_workspace();
    repo.append(
        &lib_rs("ash-core"),
        "pub fn widen(x: u8) -> u32 {\n    x as u32\n}\n",
    );
    assert_clippy_rejects(&repo, &clippy_lint("as_conversions"));
}

#[test]
fn allow_attribute_is_rejected_even_with_a_reason() {
    let repo = scratch_workspace();
    repo.append(
        &lib_rs("ash-core"),
        "#[allow(dead_code, reason = \"unused\")]\nfn unused() {}\n",
    );
    assert_clippy_rejects(&repo, &clippy_lint("allow_attributes"));
}

#[test]
fn inner_allow_attribute_without_reason_is_rejected() {
    let repo = scratch_workspace();
    repo.append(
        &lib_rs("ash-core"),
        "mod quiet {\n    #![allow(dead_code)]\n    fn unused() {}\n}\n",
    );
    assert_clippy_rejects(&repo, &clippy_lint("allow_attributes_without_reason"));
}

#[test]
fn unsafe_code_is_rejected() {
    let repo = scratch_workspace();
    repo.append(
        &lib_rs("ash-core"),
        "pub fn first(bytes: &[u8]) -> u8 {\n    unsafe { *bytes.as_ptr() }\n}\n",
    );
    assert_clippy_rejects(&repo, "`-F unsafe-code`");
}

#[test]
fn mod_rs_file_is_rejected() {
    let repo = scratch_workspace();
    repo.append(&lib_rs("ash-core"), "mod world;\n");
    repo.write("crates/ash-core/src/world/mod.rs", "");
    assert_clippy_rejects(&repo, &clippy_lint("mod_module_files"));
}

/// ADR 0006, clause 5: a rule builds no draw handle, so `apply` installs
/// only counts the world gave. The world alone holds the constructor and
/// the handle of a subject; `ash-core` exposes no constructor; a handle
/// has no copy and no default; the constructor of the unit tests is absent
/// from the library build.
#[test]
fn a_rule_cannot_build_a_draw_handle() {
    let repo = scratch_workspace();
    repo.append(
        "crates/ash-sim/src/combat.rs",
        "pub(crate) fn forged(store: &Store, draws: &Draws) -> [Draws; 5] {\n    \
             let subject = draws.subject();\n    \
             [\n        \
                 Draws::new(0, subject, |_| 0),\n        \
                 store.draws_of(subject),\n        \
                 <Draws as Clone>::clone(draws),\n        \
                 <Draws as Default>::default(),\n        \
                 Draws::of_unit_test(0, subject),\n    \
             ]\n}\n\
         pub fn from_core() {\n    let _ = ash_core::draw::Draws::new(0, EntityId::new(0), |_| 0);\n}\n",
    );
    let (success, stderr) = clippy(&repo);
    assert!(!success, "{stderr}");
    for refused in [
        "associated function `new` is private",
        "no method named `draws_of` found",
        "Clone` is not satisfied",
        "Default` is not satisfied",
        "named `of_unit_test` found",
        "`Draws` in `draw`",
    ] {
        assert!(stderr.contains(refused), "{refused} not refused: {stderr}");
    }
}

/// Spec 0006, decision (c): the readers that serve the server are methods
/// of the world, so `perception` keeps no reader that takes one. The probe
/// sits inside `ash-sim`: a reader left `pub(crate)` would still compile.
#[test]
fn the_readers_of_the_server_are_methods_of_the_world() {
    let repo = scratch_workspace();
    repo.append(
        &lib_rs("ash-sim"),
        "pub fn read(world: &world::World, character: ash_core::entity::EntityId) {\n    \
             let _ = perception::snapshot(world, character);\n    \
             let _ = perception::turn(world, character);\n}\n",
    );
    let (success, stderr) = clippy(&repo);
    assert!(!success, "{stderr}");
    for missing in [
        "cannot find function `snapshot` in module `perception`",
        "cannot find function `turn` in module `perception`",
    ] {
        assert!(stderr.contains(missing), "{missing} not reported: {stderr}");
    }
}

/// Spec 0006, S2b (ADR 0008, clause 3): a rule and a perception take the
/// store, so each call that hands them the world fails to compile. The
/// probe sits in `world.rs`, the one module that may still name the world.
#[test]
fn a_rule_receives_the_store_and_no_world() {
    let repo = scratch_workspace();
    repo.append(
        "crates/ash-sim/src/world.rs",
        "pub fn probe(world: &World, actor: EntityId) {\n    \
             let perception = crate::perception::Perception::of(world, actor);\n    \
             let choice = crate::controller::Choice {\n        \
                 action: crate::action::Action::Wait,\n        \
                 intention: None,\n        \
                 ignored: Vec::new(),\n    \
             };\n    \
             let mut draws = world.draws_of(actor);\n    \
             let _ = crate::action::resolve(world, &perception, actor, choice, &mut draws);\n    \
             let _ = crate::death::arrival(world, actor);\n    \
             let _ = crate::healing::time_to_a_whole_body(world, actor);\n}\n",
    );
    let (success, stderr) = clippy(&repo);
    assert!(!success, "{stderr}");
    let refused = stderr.matches("expected `&Store`, found `&World`").count();
    assert_eq!(refused, 4, "{stderr}");
}

/// ADR 0008, clause 3: every rule the crate can call takes the store, not
/// only the entry points above. `action::becomes`, which `World::offers_of`
/// calls, could take the world back while `resolve` inlined its body.
#[test]
fn every_rule_the_crate_can_call_receives_the_store() {
    let repo = scratch_workspace();
    repo.append(
        "crates/ash-sim/src/world.rs",
        "pub fn probe(world: &World, actor: EntityId) {\n    \
             let perception = crate::perception::Perception::of(world.store(), actor);\n    \
             let mut draws = world.draws_of(actor);\n    \
             let east = ash_core::tile::Direction::East;\n    \
             let body = world.store().body(actor);\n    \
             let wait = crate::action::Action::Wait;\n    \
             let extra = ash_core::time::ActionCost::new(0);\n    \
             let plan = world.store().body_plan(actor);\n    \
             let cost = wait.cost(plan, body, world.store().speed(actor), extra);\n    \
             let waited = crate::perception::Outcome::Waited;\n    \
             let _ = crate::action::becomes(world, &perception, actor, wait);\n    \
             let _ = crate::combat::move_attacks(world, &perception, actor, east);\n    \
             let _ = crate::combat::attack(world, actor, east, None, &mut draws);\n    \
             let _ = crate::combat::struck(world, actor, waited);\n    \
             let _ = crate::combat::perceived_health(world, actor, body, body);\n    \
             let _ = crate::death::effects(world, actor);\n    \
             let _ = crate::healing::waited(world, actor, cost);\n    \
             let _ = crate::intention::written(world, actor, None);\n}\n",
    );
    let (success, stderr) = clippy(&repo);
    assert!(!success, "{stderr}");
    let refused = stderr.matches("expected `&Store`, found `&World`").count();
    assert_eq!(refused, 8, "{stderr}");
}

/// ADR 0008, clause 4: a copy of the store gives a rule no world to run
/// ahead, no seed, no command log, no perceived change and no draw handle.
#[test]
fn a_rule_cannot_run_a_copy_of_the_world_ahead() {
    let repo = scratch_workspace();
    repo.append(
        "crates/ash-sim/src/combat.rs",
        "pub(crate) fn ahead(store: &crate::world::Store) {\n    \
             let copy = store.clone();\n    \
             let _ = copy.submit(crate::action::Action::Wait);\n    \
             let _ = copy.seed;\n    \
             let _ = copy.command_log();\n    \
             let _ = copy.perceived_changes();\n    \
             let _ = copy.draws_of(EntityId::new(0));\n    \
             let _: crate::world::World = copy;\n}\n",
    );
    let (success, stderr) = clippy(&repo);
    assert!(!success, "{stderr}");
    for refused in [
        "no method named `submit` found",
        "no field `seed` on type",
        "no method named `command_log` found",
        "no method named `perceived_changes` found",
        "no method named `draws_of` found",
        "expected `World`, found `Store`",
    ] {
        assert!(stderr.contains(refused), "{refused} not refused: {stderr}");
    }
}

#[test]
fn simulation_crates_keep_overflow_checks_in_release() {
    let repo = scratch_workspace();
    let output = Command::new(cargo())
        .args([
            "build",
            "--release",
            "--verbose",
            "--package",
            "ash-core",
            "--package",
            "ash-sim",
        ])
        .current_dir(repo.root())
        .env("CARGO_TARGET_DIR", repo.root().join("target"))
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    for krate in ["ash_core", "ash_sim"] {
        let rustc = stderr
            .lines()
            .find(|line| line.contains(&format!("--crate-name {krate} ")))
            .unwrap_or_else(|| panic!("no rustc call for {krate}: {stderr}"));
        assert!(rustc.contains("overflow-checks=on"), "{rustc}");
    }
}

#[test]
fn test_step_reports_every_failing_target() {
    let repo = TestRepo::new();
    repo.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"probe\"]\nresolver = \"3\"\n",
    );
    repo.write(
        "probe/Cargo.toml",
        "[package]\nname = \"probe\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    );
    repo.write("probe/src/lib.rs", "");
    for target in ["first", "second"] {
        repo.write(
            &format!("probe/tests/{target}.rs"),
            "#[test]\nfn fails() {\n    panic!();\n}\n",
        );
    }
    let output = step("test")
        .command(repo.root())
        .env("CARGO_TARGET_DIR", repo.root().join("target"))
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{stderr}");
    for target in ["--test first", "--test second"] {
        assert!(stderr.contains(target), "{target} not reported: {stderr}");
    }
}

#[test]
fn missing_cargo_plugin_fails_with_install_command() {
    let error = require_subcommand("xtask-test-missing-plugin", "cargo install it").unwrap_err();
    assert!(error.contains("cargo install it"), "{error}");
}
