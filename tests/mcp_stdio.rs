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
            "agent_workflow",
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
    let workflow = std::fs::read_to_string(parent["workflow_path"].as_str().unwrap()).unwrap();
    for term in ["order_ready", "order_actions", "task order-for", "Quick"] {
        assert!(
            workflow.contains(term) && briefing.contains(term),
            "missing {term}"
        );
    }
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

    assert!(
        approval["next_action"]
            .as_str()
            .unwrap()
            .contains("Do not poll")
    );
    assert_eq!(
        approval["report_expected_version"],
        approval["activity_version"]
    );
    let workflow = |id: &str, credential: &str| {
        let mut messages = initialized();
        messages.push(call(
            3,
            "agent_workflow",
            json!({"run_id":id,"registration_key":credential}),
        ));
        run_mcp(dir.path(), &messages)[1]["result"]["structuredContent"].clone()
    };
    let pending = workflow(run_id, key);
    assert_eq!(pending["pending_approvals"][0]["id"], approval_id);
    assert_eq!(pending["activity_version"], approval["activity_version"]);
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

    assert_eq!(
        workflow(other["run_id"].as_str().unwrap(), other_key)["pending_approvals"],
        json!([])
    );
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
    let refreshed = workflow(run_id, key);
    assert_eq!(refreshed["pending_approvals"], json!([]));
    assert_eq!(
        refreshed["activity_version"],
        checked[1]["result"]["structuredContent"]["report_expected_version"]
    );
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
    assert!(rules.contains("agentspaces_register_agent"));
    assert!(rules.contains(r#"space="alpha""#));
    assert!(rules.contains(r#"task="work""#));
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
            "embedded prompt",
            "first tool call",
            "Inspect callers",
            "Reading placeholder notes",
            "Before the first source edit",
            "entry symbol",
            "Do not poll",
            "order_ready",
            "task order-for",
            "ASSIGNMENT.md",
            "TODO.md",
            "MEMORY.md",
        ] {
            assert!(guidance.contains(term), "missing {term}");
        }
        let import = std::fs::read_to_string(folder.join("CLAUDE.md")).unwrap();
        for term in ["ASSIGNMENT.md", "TODO.md", "MEMORY.md", "before pausing"] {
            assert!(import.contains(term), "missing Claude guidance for {term}");
        }
        assert!(guidance.contains("Bernard does not track whether you updated them"));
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
    q.push(call(2, "agent_workflow", json!({"run_id":"unknown"})));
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

#[test]
fn workflow_notifies_a_registered_writer_about_a_late_repository() {
    let dir = setup();
    let root = dir.path();
    let key = "late-attachment-key-0123456789";
    let mut requests = initialized();
    requests.push(register(2, "work", key, None));
    let initial = run_mcp(root, &requests);
    let agent = &initial[1]["result"]["structuredContent"];
    assert_eq!(agent["order_actions"], json!([]));
    let id = agent["agent_id"].as_str().unwrap();
    let src = root.join("fixture");
    std::fs::create_dir(&src).unwrap();
    std::fs::write(src.join("app.rs"), "fn main() {}\n").unwrap();
    for args in [
        &["init", "-q"][..],
        &["add", "app.rs"],
        &[
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "app",
        ],
    ] {
        assert!(
            Command::new("git")
                .args(args)
                .current_dir(&src)
                .output()
                .unwrap()
                .status
                .success()
        );
    }
    let repo = cli(
        root,
        &[
            "task",
            "attach",
            "alpha",
            "work",
            "app",
            "--from",
            src.to_str().unwrap(),
        ],
    );
    assert_eq!(repo["order_review"]["onboarding"]["author_agent"], id);
    let mut activity = initialized();
    activity.push(call(3,"report_activity",json!({"registration_key":key,"run_id":agent["run_id"],"status":"working","expected_version":0,"activity":"Checking guidance"})));
    let updated = run_mcp(root, &activity);
    let workflow = &updated[1]["result"]["structuredContent"]["workflow"];
    assert_eq!(workflow["order_actions"][0]["action"], "author_draft");
    assert!(!workflow["document_issues"].as_array().unwrap().is_empty());
    assert_eq!(cli(root, &["agent", "workflow", &id[..8]]), *workflow);
    let action = &workflow["order_actions"][0];
    assert_eq!(action["order_ready"], false);
    assert!(action.get("authoring_path").is_none());
    let path = action["draft_path"].as_str().unwrap();
    let draft = std::fs::read_to_string(path).unwrap();
    assert!(draft.contains("counterexample"));
    assert!(draft.contains("Default to no change"));
    assert!(draft.contains("reuse its ID"));
    assert!(draft.trim_end().ends_with("## Observations"));
    assert!(draft.contains(id));
    assert!(draft.contains("status: draft"));
    for (name, body) in [
        (
            "assignment_path",
            "Outcome: review\nScope: app\nCheck: inspect",
        ),
        ("todo_path", "- [x] inspected"),
        ("memory_path", "Evidence: inspected\nNext: none"),
    ] {
        let file = agent[name].as_str().unwrap();
        let template = std::fs::read_to_string(file).unwrap();
        let normalized = template.replace("\r\n", "\n");
        let (header, _) = normalized.split_once("\n\n").unwrap();
        assert!(header.contains("<!-- Agent prompt:"));
        std::fs::write(file, format!("{header}\n\n{body}\n")).unwrap();
    }
    let b = bernard::Bernard::open(root).unwrap();
    assert!(
        b.finish_agent(id, "Premature")
            .unwrap_err()
            .to_string()
            .contains("ORDER.md")
    );
    let read = b
        .order_read("alpha", "work", "app", "app.rs:1-1", Some(id))
        .unwrap();
    let body = format!(
        "{}\n## Language\n- L1 | rust | function | .\n Require: use main\n Avoid: extra entry points\n Evidence: {}\n Check: compile\n## Framework\n- N/A | standalone\n## Repository\n- R1 | app | file | app.rs\n Require: one entry point\n Avoid: duplicate startup\n Evidence: {}\n Check: run app\n## Observations\n",
        draft.split("## Language").next().unwrap(),
        read["citation"].as_str().unwrap(),
        read["citation"].as_str().unwrap()
    );
    // A new ID and a different check do not justify repeating a decision.
    let duplicate = body.replace("## Observations", &format!(
        "- R2 | app | file | app.rs\n Require: one entry point\n Avoid: duplicate startup\n Evidence: {}\n Check: alternate check\n## Observations",
        read["citation"].as_str().unwrap()
    ));
    std::fs::write(path, &duplicate).unwrap();
    let rejected = run_mcp(root, &requests);
    let action = &rejected[1]["result"]["structuredContent"]["order_actions"][0];
    assert_eq!(action["action"], "author_draft");
    assert!(
        action["remaining"]
            .as_str()
            .unwrap()
            .contains("R2 duplicates R1")
    );
    assert!(b.finish_agent(id, "Duplicate").is_err());
    assert_eq!(std::fs::read_to_string(path).unwrap(), duplicate);
    std::fs::write(path, &body).unwrap();
    b.order_read("alpha", "work", "app", "app.rs:1-1", Some(id))
        .unwrap();
    let retry = run_mcp(root, &requests);
    let resumed = &retry[1]["result"]["structuredContent"];
    assert_eq!(
        resumed["order_actions"][0]["action"],
        "request_owner_review"
    );
    assert_eq!(resumed["order_actions"][0]["order_ready"], false);
    assert_eq!(resumed["run_id"], agent["run_id"]);
    assert_eq!(std::fs::read_to_string(path).unwrap(), body);
    b.finish_agent(id, "Draft ready for review").unwrap();
}

#[test]
fn optional_templates_are_shared_recoverable_and_never_precreate_task_work() {
    let dir = setup();
    let root = dir.path();
    let library = root.join("instructions/templates");
    let spec = library.join("SPEC.md");
    let plan = library.join("PLAN.md");
    let original = std::fs::read(&spec).unwrap();
    assert!(original.starts_with(b"---"));
    std::fs::write(&plan, "custom plan").unwrap();
    std::fs::remove_file(&spec).unwrap();
    let mut requests = initialized();
    requests.push(register(
        2,
        "work",
        "optional-doc-templates-0123456789",
        None,
    ));
    for _ in 0..2 {
        let response = run_mcp(root, &requests);
        let agent = &response[1]["result"]["structuredContent"];
        let returned = std::path::Path::new(agent["templates_path"].as_str().unwrap());
        assert_eq!(
            returned.canonicalize().unwrap(),
            library.canonicalize().unwrap()
        );
        assert!(
            agent["briefing"]
                .as_str()
                .unwrap()
                .contains("templates_path")
        );
        assert_eq!(std::fs::read(&spec).unwrap(), original);
        assert_eq!(std::fs::read_to_string(&plan).unwrap(), "custom plan");
        for name in [
            "SPEC",
            "EVIDENCE",
            "FINDINGS",
            "FLOWS",
            "HANDOFF",
            "AMENDMENT",
            "PRODUCT",
            "DECISIONS",
            "ARCHITECTURE",
        ] {
            let content = std::fs::read_to_string(returned.join(format!("{name}.md"))).unwrap();
            assert!(content.contains("<!-- Agent prompt:"), "{name}");
        }
        let task = root.join("spaces/alpha/tasks/work");
        assert!(!task.join("docs/product/SPEC.md").exists());
        assert!(!task.join("docs/engineering/PLAN.md").exists());
    }
}

#[test]
fn agent_selects_scope_without_note_freshness_tracking() {
    use std::fs;
    let tmp = setup();
    let root = tmp.path();
    let source = root.join("source");
    fs::create_dir_all(source.join("pay")).unwrap();
    fs::create_dir_all(source.join("other")).unwrap();
    fs::write(source.join("pay/total.py"), "def total(): return 1\n").unwrap();
    fs::write(source.join("other/report.py"), "def report(): return 0\n").unwrap();
    let git = |dir: &std::path::Path, args: &[&str]| {
        let status = Command::new("git")
            .current_dir(dir)
            .args([
                "-c",
                "user.name=test",
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .status()
            .unwrap();
        assert!(status.success());
    };
    git(&source, &["init", "-q"]);
    git(&source, &["add", "."]);
    git(&source, &["commit", "-qm", "initial"]);
    let key = "scope-test-key-0123456789";
    let register_again = || {
        let mut req = initialized();
        req.push(register(3, "work", key, None));
        run_mcp(root, &req)[1]["result"]["structuredContent"].clone()
    };
    let agent = register_again();
    let aid = agent["agent_id"].as_str().unwrap();
    let repo = cli(
        root,
        &[
            "task",
            "attach",
            "alpha",
            "work",
            "shop",
            "--from",
            source.to_str().unwrap(),
        ],
    );
    let checkout = std::path::Path::new(repo["path"].as_str().unwrap());
    let request = |name: &str, extra: Value| {
        let mut args = json!({"run_id":agent["run_id"],"registration_key":key});
        args.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let mut req = initialized();
        req.push(call(3, name, args));
        run_mcp(root, &req)[1]["result"].clone()
    };
    let refresh = || request("agent_workflow", json!({}))["structuredContent"].clone();
    let report = |version: i64, status: &str| {
        request(
            "report_activity",
            json!({
                "expected_version":version,"status":status,"activity":"Reviewing billing","reason":"Checking scope"
            }),
        )
    };
    assert_eq!(
        request(
            "agent_workflow",
            json!({"registration_key":"different-session-123456"})
        )["isError"],
        true
    );
    assert_eq!(refresh()["declared_paths"], json!({}));
    let file = |key: &str| std::path::PathBuf::from(agent[key].as_str().unwrap());
    let brief = "Outcome: change total\nScope: Quick, billing only\nCheck: result is 2\nPath: shop pay/total.py\n";
    fs::write(
        file("assignment_path"),
        format!("{brief}Path: shop ../escape\n"),
    )
    .unwrap();
    assert!(
        refresh()["document_issues"]
            .to_string()
            .contains("relative-file")
            || refresh()["document_issues"]
                .to_string()
                .contains("relative file")
    );
    fs::write(file("assignment_path"), brief).unwrap();
    let before = refresh();
    assert_eq!(
        before["order_actions"][0]["scope"]["gaps"],
        json!(["pay/total.py"])
    );
    let b = bernard::Bernard::open(root).unwrap();
    let read = b
        .order_read("alpha", "work", "shop", "pay/total.py:1-1", Some(aid))
        .unwrap();
    let path = std::path::PathBuf::from(before["order_actions"][0]["draft_path"].as_str().unwrap());
    let draft = fs::read_to_string(&path).unwrap();
    let proposed = format!(
        "{}## Language\n- N/A | no local language decision\n## Framework\n- N/A | standalone\n## Repository\n- R1 | billing | folder | pay/\n Require: reuse total\n Avoid: duplicate math\n Evidence: {}\n Check: total returns amount\n## Observations\n",
        draft.split("## Language").next().unwrap(),
        read["citation"].as_str().unwrap()
    );
    fs::write(&path, &proposed).unwrap();
    assert_eq!(
        refresh()["order_actions"][0]["action"],
        "request_owner_review"
    );
    assert!(
        b.order_check("alpha", "work", "shop")
            .unwrap_err()
            .to_string()
            .contains("unsampled")
    );
    fs::write(&path, proposed.replace("status: draft", "status: approved")).unwrap();
    let scoped = refresh();
    assert_eq!(scoped["order_actions"][0]["order_ready"], true);
    assert_eq!(
        scoped["order_actions"][0]["layers"]["repository"][0]["id"],
        "R1"
    );
    let todo = file("todo_path");
    let memory = file("memory_path");
    fs::write(&todo, "- [>] verify total").unwrap();
    fs::write(&memory, "Evidence: baseline returns 1\nNext: implement").unwrap();
    assert_eq!(
        report(0, "working")["structuredContent"]["activity_version"],
        1
    );
    fs::write(checkout.join("pay/total.py"), "def total(): return 2\n").unwrap();
    let dirty = refresh();
    assert_eq!(dirty["changed_paths"]["shop"], json!(["pay/total.py"]));
    assert!(!dirty["document_issues"].to_string().contains("unchanged"));
    assert_eq!(
        report(1, "working")["structuredContent"]["activity_version"],
        2
    );
    assert_eq!(
        report(2, "blocked")["structuredContent"]["activity_version"],
        3
    );
    assert_eq!(register_again()["run_id"], agent["run_id"]);
    fs::write(&todo, "- [x] verified total").unwrap();
    b.check_documents(aid).unwrap();
    // Missing Order coverage alone does not require owner intervention for routine work.
    let approved_text = fs::read_to_string(&path).unwrap();
    fs::write(&path, &proposed).unwrap();
    for flow in ["Quick", "Bounded", "Feature", "Epic", "Unclassified"] {
        fs::write(file("assignment_path"), brief.replace("Quick", flow)).unwrap();
        let action = &refresh()["order_actions"][0];
        assert_eq!(action["order_ready"], false);
        let routine = matches!(flow, "Quick" | "Bounded");
        assert_eq!(b.check_documents(aid).is_ok(), routine, "{flow}");
        if routine {
            assert!(
                action["next_step"]
                    .as_str()
                    .unwrap()
                    .contains("Missing coverage")
            );
        }
    }
    fs::write(file("assignment_path"), brief).unwrap();
    fs::write(&path, approved_text).unwrap();
    // A second edit does not force an artificial rewrite of either document.
    fs::write(checkout.join("pay/total.py"), "def total(): return 3\n").unwrap();
    b.check_documents(aid).unwrap();
    fs::write(checkout.join("extra.py"), "print(1)\n").unwrap();
    fs::write(&todo, "- [x] tested 3").unwrap();
    fs::write(&memory, "Evidence: total returned 3\nNext: none").unwrap();
    assert!(
        b.check_documents(aid)
            .unwrap_err()
            .to_string()
            .contains("extra.py")
    );
    fs::write(
        file("assignment_path"),
        format!("{brief}Path: shop extra.py\n"),
    )
    .unwrap();
    b.check_documents(aid).unwrap();
    git(checkout, &["add", "pay/total.py"]);
    git(checkout, &["commit", "-qm", "change cited code"]);
    let stale = refresh();
    assert_eq!(stale["order_actions"][0]["order_ready"], false);
    assert!(
        b.finish_agent(aid, "stale")
            .unwrap_err()
            .to_string()
            .contains("Order needs review")
    );
    assert_eq!(report(3, "completed")["isError"], true);
    let current = b
        .order_read("alpha", "work", "shop", "pay/total.py:1-1", Some(aid))
        .unwrap();
    let approved = proposed
        .replace("status: draft", "status: approved")
        .replace(
            read["citation"].as_str().unwrap(),
            current["citation"].as_str().unwrap(),
        );
    fs::write(&path, approved).unwrap();
    assert_eq!(
        report(3, "completed")["structuredContent"]["activity_version"],
        4
    );
}
