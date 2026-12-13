use std::{fs, process::Command};

use serde_json::{Value, json};

fn invoke(graph: &Value) -> std::process::Output {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("graph.json");
    fs::write(&path, serde_json::to_vec(graph).unwrap()).unwrap();
    Command::new(env!("CARGO_BIN_EXE_agentspaces"))
        .args(["task", "graph-handoff"])
        .arg(path)
        .output()
        .unwrap()
}

#[test]
fn a_changed_or_unresolved_rule_only_affects_its_dependents() {
    let previous = json!([
        {"id": "scope", "rule": "Visible page only", "needs": []},
        {"id": "count", "rule": "Count exported rows", "needs": ["scope"]},
        {"id": "preview", "rule": "Show one page", "needs": []},
    ]);
    let mut graph = json!({"previous": previous, "current": previous});
    graph["current"][0]["rule"] = json!("All matching rows");
    let output = invoke(&graph);
    assert!(output.status.success(), "{:?}", output);
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result[0]["id"], "count");
    assert_eq!(result[0]["status"], "recheck");
    assert_eq!(result[1]["id"], "preview");
    assert_eq!(result[1]["status"], "unchanged");
    graph["current"].as_array_mut().unwrap().reverse();
    assert_eq!(invoke(&graph).stdout, output.stdout);

    graph["current"][2]["rule"] = Value::Null;
    let output = invoke(&graph);
    assert!(output.status.success(), "{:?}", output);
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result[0]["status"], "blocked");
    assert_eq!(result[0]["holes"], json!(["scope"]));
}

#[test]
fn the_cli_rejects_invalid_dependencies() {
    for (dependency, message) in [
        ("missing", "Unknown dependency: missing"),
        ("scope", "Dependency cycle at: scope"),
    ] {
        let output = invoke(&json!({
            "previous": [],
            "current": [{"id": "scope", "rule": null, "needs": [dependency]}],
        }));
        assert!(!output.status.success(), "{:?}", output);
        assert!(String::from_utf8_lossy(&output.stderr).contains(message));
    }
}
