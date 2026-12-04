use super::super::verify::test_repo::TestRepo;
use super::*;

const PASS: &str = "#[test]\nfn passes() {}\n";
const FAIL: &str = "#[test]\nfn fails() {\n    panic!(\"fails\");\n}\n";

const NODE_PASS: &str = "import test from \"node:test\";\ntest(\"passes\", () => {});\n";
const NODE_FAIL: &str = "import test from \"node:test\";\ntest(\"fails\", () => {\n  throw new Error(\"fails\");\n});\n";

/// A workspace of `packages`, each with its integration tests as
/// `(name, source)` pairs and a library whose unit test fails.
fn workspace(packages: &[(&str, &[(&str, &str)])]) -> TestRepo {
    let repo = TestRepo::new();
    let members: Vec<String> = packages
        .iter()
        .map(|(package, _)| format!("\"{package}\""))
        .collect();
    repo.write(
        "Cargo.toml",
        &format!(
            "[workspace]\nresolver = \"3\"\nmembers = [{}]\n",
            members.join(", ")
        ),
    );
    for (package, tests) in packages {
        repo.write(
            &format!("{package}/Cargo.toml"),
            &format!("[package]\nname = \"{package}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n"),
        );
        repo.write(
            &format!("{package}/src/lib.rs"),
            &format!("#[cfg(test)]\nmod tests {{\n{FAIL}}}\n"),
        );
        for (test, source) in *tests {
            repo.write(&format!("{package}/tests/{test}.rs"), source);
        }
    }
    repo
}

/// A workspace whose one package passes `walk`, plus the web test
/// `test` with `source`.
fn web_workspace(test: &str, source: &str) -> TestRepo {
    let repo = workspace(&[("alpha", &[("walk", PASS)])]);
    repo.write("web/package.json", "{ \"type\": \"module\" }\n");
    repo.write(&format!("web/tests/{test}.test.js"), source);
    repo
}

/// Runs `accept` on `repo`, silenced, in its own target directory even
/// when the environment sets a shared one. The web client is not built:
/// these web tests import nothing from it.
fn accept(repo: &TestRepo, test: &str) -> Result<(), String> {
    let acceptance = resolve(repo.root(), test)?;
    let mut command = acceptance.command(repo.root());
    command
        .env("CARGO_TARGET_DIR", repo.root().join("target"))
        .stderr(Stdio::null());
    execute(&mut command, &acceptance)
}

#[test]
fn passing_test_is_accepted_without_running_its_neighbours() {
    let repo = workspace(&[
        ("alpha", &[("walk", PASS)]),
        (
            "beta",
            &[("walk_over_websocket", FAIL), ("time_passes", FAIL)],
        ),
    ]);
    accept(&repo, "walk").unwrap();
}

#[test]
fn failing_test_is_refused() {
    let repo = workspace(&[("alpha", &[("walk", FAIL)])]);
    assert!(accept(&repo, "walk").is_err());
}

#[test]
fn empty_test_is_refused() {
    let repo = workspace(&[("alpha", &[("walk", "")])]);
    assert!(accept(&repo, "walk").is_err());
}

#[test]
fn test_with_only_ignored_tests_is_refused() {
    let repo = workspace(&[(
        "alpha",
        &[("walk", "#[test]\n#[ignore]\nfn ignored() {}\n")],
    )]);
    assert!(accept(&repo, "walk").is_err());
}

#[test]
fn missing_test_is_refused() {
    let repo = workspace(&[("alpha", &[("walk", PASS)])]);
    assert!(accept(&repo, "time_passes").is_err());
}

#[test]
fn name_shared_by_two_packages_is_refused() {
    let repo = workspace(&[("alpha", &[("walk", PASS)]), ("beta", &[("walk", PASS)])]);
    assert!(accept(&repo, "walk").is_err());
}

#[test]
fn binary_named_like_a_test_does_not_make_it_ambiguous() {
    let repo = workspace(&[("alpha", &[("walk", PASS)]), ("beta", &[])]);
    repo.write("beta/src/bin/walk.rs", "fn main() {}\n");
    accept(&repo, "walk").unwrap();
}

#[test]
fn passing_web_test_is_accepted() {
    let repo = web_workspace("web_model", NODE_PASS);
    accept(&repo, "web_model").unwrap();
}

#[test]
fn failing_web_test_is_refused() {
    let repo = web_workspace("web_model", NODE_FAIL);
    assert!(accept(&repo, "web_model").is_err());
}

#[test]
fn name_of_a_web_test_and_a_cargo_test_is_refused() {
    let repo = web_workspace("walk", NODE_PASS);
    assert!(accept(&repo, "walk").is_err());
}

/// A repository whose `web/tests/` holds `files` as `(name, source)` pairs.
fn web_tests(files: &[(&str, &str)]) -> TestRepo {
    let repo = TestRepo::new();
    repo.write("web/package.json", "{ \"type\": \"module\" }\n");
    for (name, source) in files {
        repo.write(&format!("web/tests/{name}"), source);
    }
    repo
}

#[test]
fn web_step_passes_when_every_web_test_passes() {
    let repo = web_tests(&[("a.test.js", NODE_PASS), ("b.test.js", NODE_PASS)]);
    run_web_tests(repo.root()).unwrap();
}

#[test]
fn red_web_test_in_any_file_fails_the_web_step() {
    let repo = web_tests(&[("a.test.js", NODE_PASS), ("b.test.js", NODE_FAIL)]);
    let error = run_web_tests(repo.root()).unwrap_err();
    assert!(error.contains("web/tests/b.test.js"), "{error}");
}

#[test]
fn web_test_file_that_runs_no_test_fails_the_web_step() {
    let repo = web_tests(&[("a.test.js", ""), ("b.test.js", NODE_PASS)]);
    assert!(run_web_tests(repo.root()).is_err());
}

#[test]
fn web_tests_without_a_test_file_fail_the_web_step() {
    let repo = web_tests(&[("helper.js", NODE_PASS)]);
    assert!(run_web_tests(repo.root()).is_err());
}

/// The TAP output of Node 24 for `file` holding one test named `x` whose
/// result line is `result`, duration lines dropped.
fn tap(result: &str, summary: &str) -> String {
    format!(
        "TAP version 13\n# Subtest: x\n{result}\n  ---\n  type: 'test'\n  ...\n1..1\n\
             # tests 1\n{summary}\n"
    )
}

const FILE: &str = "web/tests/web_model.test.js";

#[test]
fn node_test_that_passed_counts() {
    let stdout = tap("ok 1 - x", "# pass 1\n# fail 0\n# skipped 0\n# todo 0");
    assert!(ran_a_node_test(&stdout, FILE));
}

#[test]
fn node_test_skipped_with_a_reason_does_not_count() {
    let stdout = tap(
        "ok 1 - x # SKIP later",
        "# pass 0\n# fail 0\n# skipped 1\n# todo 0",
    );
    assert!(!ran_a_node_test(&stdout, FILE));
}

#[test]
fn node_test_todo_with_a_reason_does_not_count() {
    let stdout = tap(
        "ok 1 - x # TODO soon",
        "# pass 0\n# fail 0\n# skipped 0\n# todo 1",
    );
    assert!(!ran_a_node_test(&stdout, FILE));
}

#[test]
fn node_test_that_failed_does_not_count() {
    let stdout = tap("not ok 1 - x", "# pass 0\n# fail 1\n# skipped 0\n# todo 0");
    assert!(!ran_a_node_test(&stdout, FILE));
}

#[test]
fn node_test_file_without_tests_does_not_count() {
    let stdout = tap(&format!("ok 1 - {FILE}"), "# pass 1\n# fail 0")
        .replace("# Subtest: x", &format!("# Subtest: {FILE}"));
    assert!(!ran_a_node_test(&stdout, FILE));
}

#[test]
fn node_suite_of_skipped_tests_does_not_count() {
    let stdout = "TAP version 13\n# Subtest: suite\n    # Subtest: skipped\n    \
                      ok 1 - skipped # SKIP\n      ---\n      type: 'test'\n      ...\n    \
                      1..1\nok 1 - suite\n  ---\n  type: 'suite'\n  ...\n1..1\n# tests 1\n\
                      # pass 0\n# fail 0\n# skipped 1\n# todo 0\n";
    assert!(!ran_a_node_test(stdout, FILE));
}

#[test]
fn node_output_with_a_failure_does_not_count_its_passed_tests() {
    let stdout = tap("ok 1 - x", "# pass 1\n# fail 1\n# skipped 0\n# todo 0");
    assert!(!ran_a_node_test(&stdout, FILE));
}
