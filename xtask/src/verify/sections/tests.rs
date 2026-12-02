use super::super::test_repo::TestRepo;
use super::*;

const VALID_ADR: &str =
    "# 0001\n## Status\n## Context\n## Decision\n## Alternatives considered\n## Consequences\n";

fn messages(repo: &TestRepo) -> Vec<String> {
    check(repo.root())
        .unwrap()
        .into_iter()
        .map(|violation| violation.to_string())
        .collect()
}

#[test]
fn complete_adr_passes() {
    let repo = TestRepo::new();
    repo.write("docs/adr/0001-example.md", VALID_ADR);
    assert_eq!(messages(&repo), Vec::<String>::new());
}

#[test]
fn adr_without_decision_fails() {
    let repo = TestRepo::new();
    repo.write(
        "docs/adr/0001-example.md",
        &VALID_ADR.replace("## Decision\n", ""),
    );
    assert_eq!(
        messages(&repo),
        ["docs/adr/0001-example.md: missing section `## Decision`"]
    );
}

#[test]
fn heading_inside_code_fence_does_not_count() {
    let repo = TestRepo::new();
    let fenced = VALID_ADR.replace("## Decision\n", "```\n## Decision\n```\n");
    repo.write("docs/adr/0001-example.md", &fenced);
    assert_eq!(
        messages(&repo),
        ["docs/adr/0001-example.md: missing section `## Decision`"]
    );
}

fn assert_decision_missing(content: &str) {
    let repo = TestRepo::new();
    repo.write("docs/adr/0001-example.md", content);
    assert_eq!(
        messages(&repo),
        ["docs/adr/0001-example.md: missing section `## Decision`"]
    );
}

#[test]
fn heading_inside_tilde_fence_does_not_count() {
    assert_decision_missing(&VALID_ADR.replace("## Decision\n", "~~~\n## Decision\n~~~\n"));
}

#[test]
fn shorter_fence_inside_longer_fence_does_not_close_it() {
    assert_decision_missing(&VALID_ADR.replace("## Decision\n", "````\n```\n## Decision\n````\n"));
}

#[test]
fn heading_inside_html_comment_does_not_count() {
    assert_decision_missing(&VALID_ADR.replace("## Decision\n", "<!--\n## Decision\n-->\n"));
}

#[test]
fn backticks_in_info_string_do_not_open_a_fence() {
    assert_decision_missing(&VALID_ADR.replace(
        "## Decision\n",
        "``` x ```\n## Note\n```\n## Decision\n```\n",
    ));
}

#[test]
fn comment_closed_on_its_opening_line_by_short_form() {
    for opener in ["<!-->", "<!--->"] {
        assert_decision_missing(&VALID_ADR.replace(
            "## Decision\n",
            &format!("{opener}\n```\n-->\n## Decision\n```\n"),
        ));
    }
}

#[test]
fn indented_comment_closer_ends_the_comment() {
    let repo = TestRepo::new();
    repo.write(
        "docs/adr/0001-example.md",
        &format!("<!-- note\n     end -->\n{VALID_ADR}"),
    );
    assert_eq!(messages(&repo), Vec::<String>::new());
}

#[test]
fn indented_and_closed_headings_count() {
    let repo = TestRepo::new();
    let content = VALID_ADR
        .replace("## Decision\n", "   ## Decision ##\n")
        .replace("## Context\n", "## Context\t\n");
    repo.write("docs/adr/0001-example.md", &content);
    assert_eq!(messages(&repo), Vec::<String>::new());
}

#[test]
fn four_space_indent_is_not_a_heading() {
    assert_decision_missing(&VALID_ADR.replace("## Decision\n", "    ## Decision\n"));
}

#[test]
fn nested_and_uppercase_extension_files_are_checked() {
    let repo = TestRepo::new();
    repo.write("docs/adr/archive/0001-old.md", "# 0001\n");
    repo.write("docs/specs/0002-Foo.MD", "# 0002\n");
    let paths: Vec<String> = check(repo.root())
        .unwrap()
        .into_iter()
        .map(|violation| violation.path.display().to_string())
        .collect();
    assert!(paths.contains(&"docs/adr/archive/0001-old.md".to_owned()));
    assert!(paths.contains(&"docs/specs/0002-Foo.MD".to_owned()));
}

#[test]
fn spec_without_multiplayer_impact_fails() {
    let repo = TestRepo::new();
    let spec: String = SPEC_SECTIONS
        .iter()
        .filter(|section| **section != "Multiplayer impact")
        .map(|section| format!("## {section}\n"))
        .collect();
    repo.write("docs/specs/0001-example.md", &spec);
    assert_eq!(
        messages(&repo),
        ["docs/specs/0001-example.md: missing section `## Multiplayer impact`"]
    );
}

#[test]
fn section_lists_match_template_headings_exactly() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for (template, required) in [("adr.md", ADR_SECTIONS), ("spec.md", SPEC_SECTIONS)] {
        let content = std::fs::read_to_string(root.join("docs/templates").join(template)).unwrap();
        assert_eq!(headings(&content), required, "{template}");
    }
}
