use std::{fs, path::PathBuf};

use bernard::documents::{KINDS, validate};

fn template(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("templates")
        .join(name);
    fs::read_to_string(path).unwrap()
}

#[test]
fn documents_every_template_validates_clean() {
    for kind in KINDS {
        let text = template(&format!("{kind}.md"));
        let violations = validate(kind, &text);
        assert!(violations.is_empty(), "{kind}: {violations:?}");
    }
}

#[test]
fn documents_a_missing_heading_is_named() {
    let text = template("task.md").replace("## Scope", "## Scoping");
    assert_eq!(
        validate("task", &text),
        ["missing heading: ## Scope".to_owned()]
    );
}

#[test]
fn documents_an_over_budget_document_fails() {
    let mut text = template("memory.md");
    text.push_str(&"- extra line\n".repeat(20));
    let violations = validate("memory", &text);
    assert!(
        violations.iter().any(|line| line.contains("body lines")),
        "{violations:?}"
    );
}

#[test]
fn documents_an_append_only_section_is_capped() {
    let mut text = template("order.md");
    for step in 0..11 {
        text.push_str(&format!("- extra observation {step}\n"));
    }
    let violations = validate("order", &text);
    assert_eq!(
        violations,
        ["over budget: Observations has 11 entries (max 10)".to_owned()]
    );
}

#[test]
fn documents_an_unknown_kind_fails() {
    assert_eq!(
        validate("diary", "---\n---\n"),
        ["unknown document kind: diary".to_owned()]
    );
}

#[test]
fn documents_a_missing_front_matter_key_is_named() {
    // A Windows checkout may use CRLF. Remove the field independently of its terminator.
    let text = template("task.md").replace("status: draft", "");
    assert!(!text.lines().any(|line| line.starts_with("status:")));
    let violations = validate("task", &text);
    assert!(
        violations.contains(&"missing front-matter key: status".to_owned()),
        "{violations:?}"
    );
}

#[test]
fn legacy_agent_front_matter_still_validates_as_legacy() {
    let errors = validate("todo", "---\ntype: todo\n---\n## Next action\n");
    assert!(errors.contains(&"missing front-matter key: status".to_owned()));
}

#[test]
fn writing_prompts_live_in_the_documents() {
    for name in [
        "spec.md",
        "plan.md",
        "assignment.md",
        "todo.md",
        "memory.md",
        "SPACE.md",
        "task.md",
        "amendment.md",
        "evidence.md",
        "findings.md",
        "flows.md",
        "handoff.md",
        "space-docs/engineering/ARCHITECTURE.md",
        "space-docs/product/PRODUCT.md",
        "space-docs/product/DECISIONS.md",
        "order.md",
    ] {
        let body = template(name);
        assert_eq!(body.matches("<!-- Agent prompt:").count(), 1, "{name}");
        let prompt = body
            .split_once("<!-- Agent prompt:")
            .unwrap()
            .1
            .split_once(" -->")
            .expect("closed author instructions")
            .0;
        assert!(
            prompt.contains("Review:") && prompt.contains('?'),
            "{name}: missing review question"
        );
    }
}

#[test]
fn planning_templates_require_reviewable_decisions() {
    for (kind, heading) in [
        ("spec", "Transitions"),
        ("spec", "Acceptance scenarios"),
        ("spec", "Exclusions"),
        ("plan", "Boundaries"),
        ("plan", "Integration and QA"),
        ("plan", "Rollout and rollback"),
    ] {
        let title = format!("## {heading}");
        let incomplete = template(&format!("{kind}.md")).replace(&title, "");
        assert!(validate(kind, &incomplete).contains(&format!("missing heading: {title}")));
    }
}

#[test]
fn todo_upgrades_preserve_earlier_prompts_without_ignoring_unknown_lines() {
    let original = "<!-- Agent prompt: Replace the example with one step per line. Use [ ] pending, [>] active (at most one), [!] blocked with reason, [x] verified. Update as each step changes. -->";
    let old = format!("# TODO\n{original}\n- [x] verified\n");
    assert!(validate("todo", &old).is_empty());
    assert!(
        !validate(
            "todo",
            &old.replace(original, "<!-- Agent prompt: - [ ] work -->")
        )
        .is_empty()
    );
}

#[test]
fn order_reuse_example_has_the_spec_structure() {
    let example = include_str!("../docs/ORDER-REUSE.example.md");
    assert!(validate("spec", example).is_empty());
}
