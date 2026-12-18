use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};
use tempfile::tempdir;

fn cli(workspace: &std::path::Path, args: &[&str]) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_agentspaces"))
        .arg("--workspace")
        .arg(workspace)
        .args(args)
        .output()
        .expect("run agentspaces CLI");
    assert!(
        output.status.success(),
        "CLI failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap_or(Value::Null)
}

fn rpc(id: u64, method: &str, params: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"method":method,"params":params})
}

fn call(id: u64, tool: &str, arguments: Value) -> Value {
    rpc(id, "tools/call", json!({"name":tool,"arguments":arguments}))
}

fn run_mcp(workspace: &std::path::Path, requests: &[Value]) -> Vec<Value> {
    run_mcp_context(workspace, requests, None)
}

fn run_mcp_context(
    workspace: &std::path::Path,
    requests: &[Value],
    task: Option<&str>,
) -> Vec<Value> {
    run_mcp_launch(workspace, requests, task, None)
}

fn run_mcp_launch(
    workspace: &std::path::Path,
    requests: &[Value],
    task: Option<&str>,
    launch: Option<&str>,
) -> Vec<Value> {
    let mut server = Command::new(env!("CARGO_BIN_EXE_agentspaces"));
    server
        .env_remove("AGENTSPACES_WORKSPACE")
        .env_remove("AGENTSPACES_SPACE")
        .env_remove("AGENTSPACES_TASK");
    server
        .env_remove("AGENTSPACES_LAUNCH")
        .env_remove("CODEX_THREAD_ID");
    server
        .env_remove("AGENTSPACES_CHECKIN")
        .env_remove("AGENTSPACES_RESUME");
    if let Some(nonce) = launch {
        // Synthetic sessions must never invoke the developer's installed clients.
        server.env("PATH", workspace);
        if workspace.join(format!(".checkin-{nonce}")).exists() {
            server.env("AGENTSPACES_CHECKIN", nonce);
        }
        server.env("AGENTSPACES_LAUNCH", nonce);
    }
    if let Some(task) = task {
        server
            .env("AGENTSPACES_WORKSPACE", workspace)
            .env("AGENTSPACES_SPACE", "alpha")
            .env("AGENTSPACES_TASK", task);
    }
    let mut child = server
        .arg("--workspace")
        .arg(workspace)
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start MCP server");
    {
        let input = child.stdin.as_mut().unwrap();
        for request in requests {
            serde_json::to_writer(&mut *input, request).unwrap();
            input.write_all(b"\n").unwrap();
        }
    }
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "MCP failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn setup() -> tempfile::TempDir {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let output = Command::new(env!("CARGO_BIN_EXE_agentspaces"))
        .arg("--workspace")
        .arg(root)
        .arg("init")
        .output()
        .unwrap();
    assert!(output.status.success());
    cli(root, &["space", "create", "alpha", "--title", "Alpha"]);
    cli(root, &["space", "create", "beta", "--title", "Beta"]);
    cli(
        root,
        &["task", "create", "alpha", "work", "--title", "Work"],
    );
    cli(
        root,
        &["task", "create", "beta", "foreign", "--title", "Foreign"],
    );
    dir
}

fn initialized() -> Vec<Value> {
    vec![
        rpc(
            1,
            "initialize",
            json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"integration-test","version":"1"}}),
        ),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
    ]
}

fn register(id: u64, task: &str, key: &str, parent: Option<&str>) -> Value {
    let mut args =
        json!({"space":"alpha","task":task,"activity":"Starting work","registration_key":key});
    if let Some(parent) = parent {
        args["parent_agent_id"] = json!(parent);
        args["role"] = json!("reviewer");
    }
    call(id, "register_agent", args)
}

#[test]
fn launched_task_rejects_stale_client_instructions() {
    let dir = setup();
    let mut requests = initialized();
    requests.push(register(2, "work", "task-bound-key-0123456789", None));
    let rejected = run_mcp_context(dir.path(), &requests, Some("other"));
    assert_eq!(rejected[1]["error"]["code"], -32602);
    assert_eq!(cli(dir.path(), &["overview", "--json"]), json!([]));
    let accepted = run_mcp_context(dir.path(), &requests, Some("work"));
    assert!(
        accepted[1]["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("repositories")
    );
}

#[test]
fn mcp_registers_parent_and_child_and_returns_durable_scaffold_paths() {
    let dir = setup();
    let mut requests = initialized();
    requests.push(rpc(2, "tools/list", json!({})));
    requests.push(register(3, "work", "parent-key-0123456789", None));
    let output = run_mcp(dir.path(), &requests);
    assert_eq!(output.len(), 3); // initialized notification has no response
    assert!(
        output[0]["result"]["instructions"]
            .as_str()
            .unwrap()
            .contains("register_agent")
    );
    let names: Vec<_> = output[1]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "register_agent",
            "report_activity",
            "request_approval",
            "check_approval",
            "repository_graph",
            "record_flow"
        ]
    );
    let tools = output[1]["result"]["tools"].as_array().unwrap();
    for tool in tools {
        assert!(
            tool["annotations"].is_object(),
            "tool {} must declare annotations",
            tool["name"]
        );
    }
    let register_tool = tools
        .iter()
        .find(|tool| tool["name"] == "register_agent")
        .unwrap();
    assert_eq!(register_tool["annotations"]["idempotentHint"], true);
    let parent: Value = serde_json::from_str(
        output[2]["result"]["structuredContent"]
            .as_str()
            .unwrap_or(""),
    )
    .unwrap_or_else(|_| output[2]["result"]["structuredContent"].clone());
    assert!(!parent["agent_id"].as_str().unwrap().is_empty());
    let briefing = parent["briefing"].as_str().unwrap();
    for term in ["ASSIGNMENT.md", "TODO.md", "MEMORY.md", "task_brief_path"] {
        assert!(briefing.contains(term));
    }
    assert!(
        std::path::Path::new(parent["task_brief_path"].as_str().unwrap())
            .ends_with("spaces/alpha/tasks/work/TASK.md")
    );
    for key in [
        "space_brief_path",
        "task_brief_path",
        "assignment_path",
        "todo_path",
        "memory_path",
        "pact_path",
        "workflow_path",
        "docs_path",
    ] {
        let path = std::path::Path::new(parent[key].as_str().unwrap());
        assert!(path.is_file(), "expected durable path {key}: {path:?}");
    }

    let mut child_requests = initialized();
    child_requests.push(register(
        4,
        "work",
        "child-key-01234567890",
        parent["agent_id"].as_str(),
    ));
    let child_output = run_mcp(dir.path(), &child_requests);
    let child: Value = serde_json::from_str(
        child_output[1]["result"]["structuredContent"]
            .as_str()
            .unwrap_or(""),
    )
    .unwrap_or_else(|_| child_output[1]["result"]["structuredContent"].clone());
    assert_eq!(
        child["pact_text"],
        std::fs::read_to_string(dir.path().join("instructions/PACT.md")).unwrap()
    );
    assert_ne!(child["agent_id"], parent["agent_id"]);
    assert_ne!(child["run_id"], parent["run_id"]);
    assert_eq!(child["role"], "reviewer");
}

#[test]
fn mcp_rejects_foreign_task_and_ignores_no_id_mutation() {
    let dir = setup();
    let mut requests = initialized();
    requests.push(register(3, "foreign", "foreign-key-01234567890", None));
    requests.push(call(0, "register_agent", json!({
        "space":"alpha","task":"work","activity":"Should be ignored","registration_key":"ignored-key-0123456789"
    })).as_object().map(|obj| {
        let mut no_id = obj.clone();
        no_id.remove("id");
        Value::Object(no_id)
    }).unwrap());
    let output = run_mcp(dir.path(), &requests);
    assert_eq!(output.len(), 2); // initialize and failed registration; no-id call is silent
    assert_eq!(output[1]["id"], 3);
    let result = &output[1]["result"];
    assert_eq!(result["isError"], true);
    let text = result["content"][0]["text"].as_str().unwrap();
    assert!(
        text.contains("invalid:") || text.contains("conflict:"),
        "unexpected error text: {text}"
    );
    assert!(text.contains("Next:"));
    assert_eq!(result["structuredContent"]["error"]["code"], "invalid");
    assert_eq!(result["structuredContent"]["error"]["retryable"], false);
    assert!(
        result["structuredContent"]["error"]["next"]
            .as_str()
            .is_some_and(|next| !next.is_empty())
    );
    assert!(
        cli(dir.path(), &["overview", "--json"])
            .as_array()
            .is_some_and(|rows| rows.is_empty())
    );
}

#[test]
fn mcp_reports_parse_invalid_params_and_oversized_frames_without_stderr_data() {
    let dir = setup();
    let mut child = Command::new(env!("CARGO_BIN_EXE_agentspaces"))
        .arg("--workspace")
        .arg(dir.path())
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let input = child.stdin.as_mut().unwrap();
    input.write_all(b"{\n").unwrap();
    serde_json::to_writer(&mut *input, &rpc(1, "initialize", json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}))).unwrap();
    input.write_all(b"\n").unwrap();
    serde_json::to_writer(
        &mut *input,
        &json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
    )
    .unwrap();
    input.write_all(b"\n").unwrap();
    serde_json::to_writer(&mut *input, &call(2, "register_agent", json!({"space":"alpha","task":"work","registration_key":"valid-registration-key","activity":"x","unexpected":true}))).unwrap();
    input.write_all(b"\n").unwrap();
    input.write_all(&vec![b'x'; 65 * 1024]).unwrap();
    input.write_all(b"\n").unwrap();
    drop(child.stdin.take());
    let output = child.wait_with_output().unwrap();
    assert!(
        output.stderr.is_empty(),
        "MCP should keep stdout as the protocol stream and avoid diagnostic noise"
    );
    let lines: Vec<Value> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[0]["error"]["code"], -32700);
    assert_eq!(lines[1]["result"]["protocolVersion"], "2025-11-25");
    assert_eq!(lines[2]["error"]["code"], -32602);
    assert_eq!(lines[3]["error"]["code"], -32700);
}

#[test]
fn report_activity_checks_key_and_expected_version() {
    let dir = setup();
    let key = "activity-key-01234567890";
    let mut requests = initialized();
    requests.push(register(3, "work", key, None));
    let output = run_mcp(dir.path(), &requests);
    let registration = output[1]["result"]["structuredContent"].clone();
    let run_id = registration["run_id"].as_str().unwrap();

    let mut update = initialized();
    update.push(call(
        3,
        "report_activity",
        json!({
            "run_id":run_id,"registration_key":key,"expected_version":0,
            "status":"blocked","activity":"Waiting for owner input","reason":"Need a decision"
        }),
    ));
    let updated = run_mcp(dir.path(), &update);
    assert_eq!(updated[1]["result"]["isError"], false);
    assert_eq!(
        updated[1]["result"]["structuredContent"]["activity_version"],
        1
    );

    let mut stale = initialized();
    stale.push(call(
        3,
        "report_activity",
        json!({
            "run_id":run_id,"registration_key":key,"expected_version":0,
            "status":"working","activity":"Stale update"
        }),
    ));
    let stale_out = run_mcp(dir.path(), &stale);
    assert_eq!(stale_out[1]["result"]["isError"], true);

    let mut forged = initialized();
    forged.push(call(
        3,
        "report_activity",
        json!({
            "run_id":run_id,"registration_key":"wrong-key-01234567890","expected_version":1,
            "status":"working","activity":"Forged update"
        }),
    ));
    let forged_out = run_mcp(dir.path(), &forged);
    assert_eq!(forged_out[1]["result"]["isError"], true);
    assert!(!forged_out[1].to_string().contains("wrong-key-01234567890"));
}

#[test]
fn approval_round_trip_requires_owner_decision_and_is_scoped_to_requester() {
    let dir = setup();
    let key = "approval-key-0123456789";
    let mut requests = initialized();
    requests.push(register(3, "work", key, None));
    let registered = run_mcp(dir.path(), &requests);
    let registration = &registered[1]["result"]["structuredContent"];
    let agent_id = registration["agent_id"].as_str().unwrap();
    let run_id = registration["run_id"].as_str().unwrap();

    let request_args = json!({
        "run_id":run_id,
        "registration_key":key,
        "request_key":"approve-design-1",
        "scope":"Proceed with the proposed API shape",
        "rationale":"The API design is ready for implementation"
    });
    let mut request = initialized();
    request.push(call(3, "request_approval", request_args.clone()));
    let first = run_mcp(dir.path(), &request);
    assert_eq!(first[1]["result"]["isError"], false);
    let approval = first[1]["result"]["structuredContent"].clone();
    let approval_id = approval["id"].as_str().expect("approval id");

    let mut repeated = initialized();
    repeated.push(call(3, "request_approval", request_args));
    let repeated_result = run_mcp(dir.path(), &repeated);
    assert_eq!(
        repeated_result[1]["result"]["structuredContent"]["id"],
        approval_id
    );

    let other_key = "other-run-key-0123456789";
    let mut other_registration = initialized();
    let mut separate = register(3, "work", other_key, None);
    separate["params"]["arguments"]["start_new"] = json!(true);
    other_registration.push(separate);
    let other_run = run_mcp(dir.path(), &other_registration);
    let other = &other_run[1]["result"]["structuredContent"];

    let mut wrong_credentials = initialized();
    wrong_credentials.push(call(
        3,
        "check_approval",
        json!({"run_id":other["run_id"],"registration_key":other_key,"approval_id":approval_id}),
    ));
    let denied = run_mcp(dir.path(), &wrong_credentials);
    assert_eq!(denied[1]["result"]["isError"], true);
    assert!(!denied[1].to_string().contains(other_key));

    let mut wrong_key = initialized();
    wrong_key.push(call(
        3,
        "check_approval",
        json!({"run_id":run_id,"registration_key":"wrong-approval-key-0123","approval_id":approval_id}),
    ));
    let denied_key = run_mcp(dir.path(), &wrong_key);
    assert_eq!(denied_key[1]["result"]["isError"], true);
    assert!(
        !denied_key[1]
            .to_string()
            .contains("wrong-approval-key-0123")
    );

    let decided = Command::new(env!("CARGO_BIN_EXE_agentspaces"))
        .arg("--workspace")
        .arg(dir.path())
        .args([
            "approval",
            "decide",
            approval_id,
            "approve",
            "--reason",
            "Owner reviewed the scope",
        ])
        .output()
        .expect("decide approval as workspace owner");
    assert!(
        decided.status.success(),
        "approval decision failed: {}",
        String::from_utf8_lossy(&decided.stderr)
    );

    let mut check = initialized();
    check.push(call(
        3,
        "check_approval",
        json!({"run_id":run_id,"registration_key":key,"approval_id":approval_id}),
    ));
    let checked = run_mcp(dir.path(), &check);
    assert_eq!(checked[1]["result"]["isError"], false);
    assert_eq!(checked[1]["result"]["structuredContent"]["id"], approval_id);
    assert_eq!(
        checked[1]["result"]["structuredContent"]["status"],
        "approved"
    );
    assert_eq!(
        checked[1]["result"]["structuredContent"]["requester_agent_id"],
        agent_id
    );
}

#[test]
fn registration_response_includes_task_brief_and_parent_role() {
    let dir = setup();
    let mut requests = initialized();
    requests.push(register(3, "work", "brief-parent-key-0123456789", None));
    let output = run_mcp(dir.path(), &requests);
    let parent = &output[1]["result"]["structuredContent"];
    assert_eq!(parent["space_title"], "Alpha");
    assert_eq!(parent["task_title"], "Work");
    assert_eq!(parent["task_kind"], "delivery");
    assert!(parent["parent_role"].is_null());
    assert!(parent["parent_status"].is_null());

    let parent_id = parent["agent_id"].as_str().unwrap();
    let mut child_requests = initialized();
    child_requests.push(register(
        4,
        "work",
        "brief-child-key-01234567890",
        Some(parent_id),
    ));
    let child_output = run_mcp(dir.path(), &child_requests);
    let child = &child_output[1]["result"]["structuredContent"];
    assert_eq!(child["space_title"], "Alpha");
    assert_eq!(child["task_title"], "Work");
    assert_eq!(child["task_kind"], "delivery");
    assert_eq!(child["parent_role"], "developer");
    assert_eq!(child["parent_status"], "registered");
}

#[test]
fn failed_registration_never_echoes_the_registration_key() {
    let dir = setup();
    let key = "conflict-key-01234567890";
    let mut requests = initialized();
    requests.push(register(3, "work", key, None));
    let first = run_mcp(dir.path(), &requests);
    assert_eq!(first[1]["result"]["isError"], false);

    let mut conflict = initialized();
    conflict.push(call(
        4,
        "register_agent",
        json!({
            "space":"alpha","task":"work","activity":"Conflicting intent",
            "registration_key":key,"role":"reviewer"
        }),
    ));
    let failed = run_mcp(dir.path(), &conflict);
    let result = &failed[1]["result"];
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["error"]["code"], "conflict");
    assert_eq!(result["structuredContent"]["error"]["retryable"], false);
    assert!(
        !failed[1].to_string().contains(key),
        "registration key must never be echoed: {result}"
    );
}

#[test]
fn task_instructions_backfill_without_replacing_custom_files() {
    let dir = setup();
    let task = dir.path().join("spaces/alpha/tasks/work");
    let agents = task.join("AGENTS.md");
    let claude = task.join("CLAUDE.md");
    let rules = std::fs::read_to_string(&agents).unwrap();
    for term in [
        "alpha / work",
        "register_agent",
        "resume_choice",
        "TODO.md",
        "MEMORY.md",
        "ASSIGNMENT.md",
    ] {
        assert!(rules.contains(term));
    }
    for folder in [dir.path(), &dir.path().join("spaces/alpha"), &task] {
        let guidance = std::fs::read_to_string(folder.join("AGENTS.md")).unwrap();
        let link = guidance
            .split("](")
            .nth(1)
            .unwrap()
            .split(')')
            .next()
            .unwrap();
        assert_eq!(
            folder.join(link).canonicalize().unwrap(),
            dir.path()
                .join("instructions/PACT.md")
                .canonicalize()
                .unwrap()
        );
        for term in [
            "pact_path",
            "entire current workspace PACT.md",
            "before proceeding",
            "WORKFLOW.md",
            "DOCS.md",
            "ENGINEERING.md",
            "QA.md",
            "parent_agent_id",
            "ASSIGNMENT.md",
            "TODO.md",
            "MEMORY.md",
        ] {
            assert!(guidance.contains(term), "missing {term}");
        }
        let import = std::fs::read_to_string(folder.join("CLAUDE.md")).unwrap();
        assert!(import.starts_with("@AGENTS.md") && import.contains("PACT.md"));
    }
    std::fs::remove_file(&agents).unwrap();
    std::fs::write(&claude, "owner rules").unwrap();
    cli(dir.path(), &["init"]);
    assert_eq!(std::fs::read_to_string(&agents).unwrap(), rules);
    assert_eq!(std::fs::read_to_string(&claude).unwrap(), "owner rules");
    std::fs::write(&agents, "custom").unwrap();
    cli(dir.path(), &["init"]);
    assert_eq!(std::fs::read_to_string(&agents).unwrap(), "custom");
}

#[test]
fn fresh_session_needs_a_choice_before_creating_another_root() {
    let dir = setup();
    let mut requests = initialized();
    let first = "first-client-key-0123456789";
    let second = "other-client-key-0123456789";
    requests.push(register(2, "work", first, None));
    requests.push(register(3, "work", first, None));
    requests.push(register(4, "work", second, None));
    let result = run_mcp(dir.path(), &requests);
    let id = result[1]["result"]["structuredContent"]["agent_id"]
        .as_str()
        .unwrap();
    assert_eq!(result[2]["result"]["structuredContent"]["agent_id"], id);
    let error = &result[3]["result"]["structuredContent"]["error"];
    assert_eq!(error["code"], "resume_choice");
    assert_eq!(error["retryable"], false);
    assert!(error["message"].as_str().unwrap().contains(&id[..8]));
    assert!(!error.to_string().contains(first));
    let count = || {
        std::fs::read_dir(dir.path().join("spaces/alpha/tasks/work/agents"))
            .unwrap()
            .count()
    };
    assert_eq!(count(), 1);
    let mut more = initialized();
    let mut separate = register(5, "work", second, None);
    separate["params"]["arguments"]["start_new"] = json!(true);
    more.push(separate);
    let other = run_mcp(dir.path(), &more);
    assert_ne!(
        other[1]["result"]["structuredContent"]["agent_id"]
            .as_str()
            .unwrap(),
        id
    );
    assert_eq!(count(), 2);
}

#[test]
fn native_launch_supplies_identity_and_another_session_must_choose() {
    let dir = setup();
    let nonce = "87654321-1111-4222-8333-012345678901";
    let launch = dir.path().join(format!(".launch-{nonce}"));
    std::fs::write(&launch, "opencode ses_first\n").unwrap();
    let mut q = initialized();
    q.push(rpc(2, "tools/list", json!({})));
    let mut bad = register(3, "work", "launched-client-0123456789", None);
    bad["params"]["arguments"]["provider"] = json!("wrong");
    q.push(bad);
    q.push(register(4, "work", "launched-client-0123456789", None));
    let out = run_mcp_launch(dir.path(), &q, Some("work"), Some(nonce));
    let props = &out[1]["result"]["tools"][0]["inputSchema"]["properties"];
    assert!(props.get("registration_key").is_some());
    for key in ["provider", "native_session_ref"] {
        assert!(props.get(key).is_none());
    }
    assert!(
        out[2]["error"]["message"]
            .as_str()
            .unwrap()
            .contains("Omit provider")
    );
    assert!(out[3]["result"]["structuredContent"]["agent_id"].is_string());
    std::fs::write(&launch, "opencode ses_next\n").unwrap();
    let mut next = initialized();
    next.push(register(5, "work", "new-client-0123456789", None));
    let out = run_mcp_launch(dir.path(), &next, Some("work"), Some(nonce));
    let e = &out[1]["result"]["structuredContent"]["error"];
    assert_eq!(e["code"], "resume_choice");
    assert!(e["message"].as_str().unwrap().contains("opencode"));
    assert_eq!(
        std::fs::read_dir(dir.path().join("spaces/alpha/tasks/work/agents"))
            .unwrap()
            .count(),
        1
    );
    let plain = run_mcp(dir.path(), &q[..3]);
    assert!(
        plain[1]["result"]["tools"][0]["inputSchema"]["properties"]
            .get("provider")
            .is_some()
    );
}

#[test]
fn managed_connection_requires_own_registration() {
    let d = setup();
    let nonce = "87654321-1111-4222-8333-012345678911";
    let file = d.path().join(format!(".checkin-{nonce}"));
    std::fs::write(&file, "").unwrap();
    let key = "managed-session-key-123456";
    let mut q = initialized();
    q.push(call(2, "repository_graph", json!({"run_id":"unknown"})));
    q.push(register(3, "work", key, None));
    q.push(register(4, "work", key, None));
    let out = run_mcp_launch(d.path(), &q, Some("work"), Some(nonce));
    assert!(
        out[1]["error"]["message"]
            .as_str()
            .unwrap()
            .contains("register_agent")
    );
    let r = &out[2]["result"]["structuredContent"];
    assert_eq!(out[3]["result"]["structuredContent"]["run_id"], r["run_id"]);
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        format!(
            "{} {}",
            r["agent_id"].as_str().unwrap(),
            r["run_id"].as_str().unwrap()
        )
    );
    let mut fresh = initialized();
    fresh.push(call(2,"report_activity",json!({"run_id":r["run_id"],"registration_key":key,"status":"working","expected_version":0,"activity":"should not run"})));
    let out = run_mcp_launch(d.path(), &fresh, Some("work"), Some(nonce));
    assert!(
        out[1]["error"]["message"]
            .as_str()
            .unwrap()
            .contains("register_agent")
    );
}
#[test]
fn dashboard_includes_empty_and_recent_and_excludes_archives() {
    let dir = setup();
    let b = bernard::Bernard::open(dir.path()).unwrap();
    for s in ["c", "d", "e", "f", "g"] {
        b.create_space(s, s).unwrap();
    }
    b.create_task("alpha", "waiting", "Waiting", false).unwrap();
    let mut q = initialized();
    q.push(register(2, "work", "dashboard-client-key-123", None));
    let result = run_mcp(dir.path(), &q);
    let id = result[1]["result"]["structuredContent"]["agent_id"]
        .as_str()
        .unwrap();
    let db = rusqlite::Connection::open(dir.path().join("state.sqlite3")).unwrap();
    db.execute("UPDATE runs SET last_activity_at=last_activity_at+100000,status='completed' WHERE agent_id=?1",[id]).unwrap();
    b.browse(|browser| {
        let view = browser.spaces(0, 5)?;
        assert_eq!(view.rows.len(), 5);
        assert!(view.more);
        assert_eq!(view.rows[0].space, "alpha");
        let tasks = browser.tasks(Some(&view.rows[0].id), 0, 25)?;
        assert_eq!(
            browser.agents(Some(&tasks.rows[0].id), 0, 25)?.rows[0].status,
            "completed"
        );
        assert_eq!(tasks.rows[1].children, 0);
        assert_eq!(
            browser
                .spaces(0, 10)?
                .rows
                .iter()
                .find(|s| s.space == "g")
                .unwrap()
                .children,
            0
        );
        Ok(())
    })
    .unwrap();
    db.execute("UPDATE agents SET archived_at=created_at WHERE id=?1", [id])
        .unwrap();
    assert_eq!(b.historical_agent(id).unwrap().status, "archived");
    assert!(b.inspect_agent(id).unwrap().is_none());
    assert_eq!(
        b.browse(|r| r.agents(None, 0, 25)).unwrap().rows[0].status,
        "archived"
    );
    db.execute(
        "UPDATE spaces SET archived_at=created_at WHERE slug='alpha'",
        [],
    )
    .unwrap();
    assert!(
        !b.browse(|r| r.spaces(0, 10))
            .unwrap()
            .rows
            .iter()
            .any(|s| s.space == "alpha")
    );
    assert!(dir.path().join("spaces/g/AGENTS.md").is_file());
    assert!(dir.path().join("spaces/g/CLAUDE.md").is_file());
}

#[test]
fn cli_and_mcp_enforce_the_same_handoff_without_consuming_a_version() {
    let dir = setup();
    let key = "handoff-key-01234567890";
    let mut requests = initialized();
    requests.push(register(3, "work", key, None));
    let result = run_mcp(dir.path(), &requests);
    let r = &result[1]["result"]["structuredContent"];
    let id = &r["agent_id"].as_str().unwrap()[..8];
    let check = || {
        Command::new(env!("CARGO_BIN_EXE_agentspaces"))
            .arg("--workspace")
            .arg(dir.path())
            .args(["agent", "check", id])
            .output()
            .unwrap()
    };
    assert!(!check().status.success());
    requests.push(call(4,"report_activity",json!({"run_id":r["run_id"],"registration_key":key,"expected_version":0,"status":"completed","activity":"Verified label"})));
    let denied = run_mcp(dir.path(), &requests);
    assert_eq!(
        denied[2]["result"]["structuredContent"]["error"]["code"],
        "incomplete_documents"
    );
    for (field, text) in [
        (
            "assignment_path",
            "Outcome: Fix label\nScope: menu\nCheck: open menu",
        ),
        ("todo_path", "- [x] open menu"),
        ("memory_path", "Evidence: menu showed label\nNext: none"),
    ] {
        std::fs::write(r[field].as_str().unwrap(), text).unwrap();
    }
    assert!(check().status.success());
    let accepted = run_mcp(dir.path(), &requests);
    assert_eq!(
        accepted[2]["result"]["structuredContent"]["activity_version"],
        1
    );
}

#[test]
fn registration_delivers_current_workspace_policy_even_after_reconnect() {
    let dir = setup();
    let path = dir.path().join("instructions/PACT.md");
    let mut requests = initialized();
    requests.push(register(3, "work", "policy-retry-key-0123456789", None));
    let mut id = None;
    for text in [
        "# Workspace policy\nFirst rule\nLast rule",
        "# Updated policy\nChanged local rule",
    ] {
        std::fs::write(&path, text).unwrap();
        let output = run_mcp(dir.path(), &requests);
        let result = &output[1]["result"];
        let r = &result["structuredContent"];
        assert_eq!(r["pact_text"], text);
        assert_eq!(
            serde_json::from_str::<Value>(result["content"][0]["text"].as_str().unwrap()).unwrap()
                ["pact_text"],
            text
        );
        assert!(r["briefing"].as_str().unwrap().contains("pact_path"));
        assert!(std::path::Path::new(r["engineering_path"].as_str().unwrap()).is_file());
        assert_eq!(id.get_or_insert(r["agent_id"].clone()), &r["agent_id"]);
    }
    std::fs::write(&path, "z".repeat(16385)).unwrap();
    let output = run_mcp(dir.path(), &requests);
    let r = &output[1]["result"]["structuredContent"];
    assert_eq!(r["agent_id"], id.unwrap());
    assert!(r["pact_text"].is_null());
    assert!(r["pact_path"].as_str().unwrap().ends_with("PACT.md"));
    std::fs::write(&path, "  ").unwrap();
    assert_eq!(run_mcp(dir.path(), &requests)[1]["result"]["isError"], true);
}
