use bernard::{
    Bernard, BernardError, CheckApproval, RegisterAgent, ReportActivity, RequestApproval,
};
use serde_json::{Map, Value, json};
use std::io::{self, BufRead, Write};

const MAX_FRAME_BYTES: usize = 64 * 1024;
const PROTOCOL_VERSIONS: &[&str] = &["2025-11-25", "2025-03-26", "2024-11-05"];
const SERVER_NAME: &str = "agentspaces";
const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");

enum Frame {
    Json(Vec<u8>),
    TooLarge,
}

pub(super) fn run(bernard: &Bernard) -> anyhow::Result<()> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut input = stdin.lock();
    let mut output = stdout.lock();
    let mut lifecycle = 0_u8;
    let (send, receive) = std::sync::mpsc::channel::<(String, String)>();
    let reader = Bernard::open(bernard.root())?;
    let worker = std::thread::spawn(move || {
        let mut selected = std::collections::HashMap::new();
        loop {
            let closing = match receive.recv_timeout(std::time::Duration::from_secs(15)) {
                Ok((id, run)) => {
                    if selected.insert(id, run).is_some() {
                        continue;
                    }
                    false
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => false,
                Err(_) => true,
            };
            for (id, run) in &selected {
                if let Ok(Some(row)) = reader.inspect_agent(id)
                    && row.run_id == *run
                    && row.native_session_ref.is_some()
                    && matches!(
                        row.provider.as_deref(),
                        Some("codex" | "opencode" | "claude" | "claude-code")
                    )
                    && let Err(error) = reader.capture_sync(id, None)
                    && closing
                {
                    eprintln!("Capture incomplete for {}: {error}", &id[..8]);
                }
            }
            if closing {
                break;
            }
        }
    });
    while let Some(frame) = read_frame(&mut input)? {
        let response = match frame {
            Frame::TooLarge => Some(parse_error()),
            Frame::Json(bytes) => handle_json(bernard, &bytes, &mut lifecycle),
        };
        if let Some(response) = response {
            serde_json::to_writer(&mut output, &response)?;
            output.write_all(b"\n")?;
            output.flush()?;
            let result = &response["result"]["structuredContent"];
            if result.get("assignment_path").is_some()
                && let (Some(agent), Some(run)) =
                    (result["agent_id"].as_str(), result["run_id"].as_str())
            {
                let _ = send.send((agent.to_owned(), run.to_owned()));
            }
        }
    }
    drop(send);
    worker
        .join()
        .map_err(|_| anyhow::anyhow!("Capture worker failed"))?;
    Ok(())
}

/// Bounded newline framing; oversized input is drained so the next frame can
/// still be processed without allocating in proportion to the hostile frame.
fn read_frame<R: BufRead>(reader: &mut R) -> io::Result<Option<Frame>> {
    let mut bytes = Vec::new();
    let mut oversized = false;
    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() {
            if oversized {
                return Ok(Some(Frame::TooLarge));
            }
            return Ok((!bytes.is_empty()).then_some(Frame::Json(bytes)));
        }
        let newline = available.iter().position(|b| *b == b'\n');
        let count = newline.map_or(available.len(), |n| n + 1);
        if !oversized {
            if bytes.len().saturating_add(count) > MAX_FRAME_BYTES {
                oversized = true;
                bytes.clear();
            } else {
                bytes.extend_from_slice(&available[..count]);
            }
        }
        reader.consume(count);
        if newline.is_some() {
            if oversized {
                return Ok(Some(Frame::TooLarge));
            }
            if bytes.last() == Some(&b'\n') {
                bytes.pop();
            }
            if bytes.last() == Some(&b'\r') {
                bytes.pop();
            }
            return Ok(Some(Frame::Json(bytes)));
        }
    }
}

fn handle_json(bernard: &Bernard, bytes: &[u8], lifecycle: &mut u8) -> Option<Value> {
    let request: Value = match serde_json::from_slice(bytes) {
        Ok(value) => value,
        Err(_) => return Some(parse_error()),
    };
    let Some(object) = request.as_object() else {
        return Some(rpc_error(Value::Null, -32600, "Invalid Request"));
    };
    let id = object.get("id").cloned();
    if object.get("jsonrpc").and_then(Value::as_str) != Some("2.0")
        || object.get("method").and_then(Value::as_str).is_none()
        || id
            .as_ref()
            .is_some_and(|v| !(v.is_string() || v.is_number()))
    {
        return Some(rpc_error(
            id.unwrap_or(Value::Null),
            -32600,
            "Invalid Request",
        ));
    }
    let method = object
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or_default();
    // A notification has no response channel. Never perform a tool mutation
    // for one, including malformed or unknown notifications.
    if id.is_none() && method != "notifications/initialized" {
        return None;
    }
    let params = object.get("params").unwrap_or(&Value::Null);
    let result = match method {
        "initialize" => {
            if *lifecycle != 0 {
                Err((-32600, "Already initialized".into()))
            } else {
                let result = initialize(params);
                if result.is_ok() {
                    *lifecycle = 1;
                }
                result
            }
        }
        "notifications/initialized" => {
            if let Some(id) = id {
                return Some(rpc_error(
                    id,
                    -32600,
                    "Notifications must not include an id",
                ));
            }
            if *lifecycle == 1 {
                *lifecycle = 2;
            }
            return None;
        }
        "ping" => Ok(json!({})),
        "tools/list" if *lifecycle == 2 => Ok(json!({"tools": tools()})),
        "tools/call" if *lifecycle == 2 => call_tool(bernard, params),
        "tools/list" | "tools/call" => Err((-32002, "Server not initialized".into())),
        _ => return id.map(|id| rpc_error(id, -32601, "Method not found")),
    };
    id.map(|id| match result {
        Ok(value) => json!({"jsonrpc":"2.0", "id":id, "result":value}),
        Err((code, message)) => rpc_error(id, code, &message),
    })
}

fn initialize(params: &Value) -> Result<Value, (i64, String)> {
    let Some(object) = params.as_object() else {
        return Err((-32602, "Invalid params".into()));
    };
    let requested = object
        .get("protocolVersion")
        .and_then(Value::as_str)
        .ok_or_else(|| (-32602, "protocolVersion is required".to_string()))?;
    if !object.get("capabilities").is_some_and(Value::is_object)
        || !object.get("clientInfo").is_some_and(Value::is_object)
    {
        return Err((-32602, "capabilities and clientInfo are required".into()));
    }
    let version = if PROTOCOL_VERSIONS.contains(&requested) {
        requested
    } else {
        PROTOCOL_VERSIONS[0]
    };
    Ok(
        json!({"protocolVersion":version,"capabilities":{"tools":{"listChanged":false}},"serverInfo":{"name":SERVER_NAME,"version":SERVER_VERSION}}),
    )
}

fn tools() -> Vec<Value> {
    vec![
        json!({
            "name":"register_agent",
            "description":"Register or resume this Run before Task work. Call once per Run; reuse the same registration_key for retries and recovery after compaction. Never write the key into a workspace file. Returns the Run identity, durable paths, attached repositories, Task title/kind, and parent role. Read approved repository Orders and WORKFLOW.md. Choose Quick, Bounded, Feature or Epic. Record checks and reviewer handoff. For Feature, Epic or requested QA read qa_path. A separate QA assignment uses role reviewer. Start the real product locally and drive user journeys. Unit and integration tests alone leave QA BLOCKED. Report blocked or completed explicitly.",
            "annotations":{"readOnlyHint":false,"destructiveHint":false,"idempotentHint":true,"openWorldHint":false},
            "inputSchema": {
                "type":"object",
                "properties": {
                    "space":{"type":"string","minLength":1,"maxLength":256},
                    "task":{"type":"string","minLength":1,"maxLength":256},
                    "activity":{"type":"string","minLength":1,"maxLength":512},
                    "registration_key":{"type":"string","minLength":16,"maxLength":512},
                    "role":{"type":"string","enum":["planner","developer","reviewer"]},
                    "parent_agent_id":{"type":"string"},
                    "provider":{"type":"string","maxLength":64},
                    "surface":{"type":"string","maxLength":64},
                    "native_session_ref":{"type":"string","maxLength":512},
                    "resume_agent_id":{"type":"string"},
                    "previous_run_key":{"type":"string"}
                },
                "required":["space","task","activity","registration_key"],
                "additionalProperties":false
            }
        }),
        json!({
            "name":"report_activity",
            "description":"Report a status change at a phase boundary or before pausing or finishing. Do not call after every edit. `completed` means this Run stopped; it does not accept the Task. `blocked` requires a reason.",
            "annotations":{"readOnlyHint":false,"destructiveHint":false,"idempotentHint":false,"openWorldHint":false},
            "inputSchema": {
                "type":"object",
                "properties": {
                    "run_id":{"type":"string","minLength":1},
                    "registration_key":{"type":"string","minLength":16,"maxLength":512},
                    "expected_version":{"type":"integer","minimum":0},
                    "status":{"type":"string","enum":["working","blocked","completed"]},
                    "activity":{"type":"string","minLength":1,"maxLength":512},
                    "reason":{"type":"string","maxLength":512}
                },
                "required":["run_id","registration_key","expected_version","status","activity"],
                "additionalProperties":false
            }
        }),
        json!({
            "name":"request_approval",
            "description":"Ask the workspace owner to decide a scoped question. Name the decision and its scope; the owner decides in the AgentSpaces CLI. Reuse request_key for retries. Callers cannot approve their own requests.",
            "annotations":{"readOnlyHint":false,"destructiveHint":false,"idempotentHint":true,"openWorldHint":false},
            "inputSchema": {
                "type":"object",
                "properties": {
                    "run_id":{"type":"string","minLength":1},
                    "registration_key":{"type":"string","minLength":16,"maxLength":512},
                    "request_key":{"type":"string","minLength":1,"maxLength":256},
                    "scope":{"type":"string","minLength":1,"maxLength":1024},
                    "rationale":{"type":"string","minLength":1,"maxLength":2048}
                },
                "required":["run_id","registration_key","request_key","scope","rationale"],
                "additionalProperties":false
            }
        }),
        json!({
            "name":"check_approval",
            "description":"Check a request you made. If pending, continue safe work or pause; do not poll in a tight loop. A decision is final for that scope; a changed scope needs a new request.",
            "annotations":{"readOnlyHint":true,"destructiveHint":false,"idempotentHint":true,"openWorldHint":false},
            "inputSchema": {
                "type":"object",
                "properties": {
                    "run_id":{"type":"string","minLength":1},
                    "registration_key":{"type":"string","minLength":16,"maxLength":512},
                    "approval_id":{"type":"string","minLength":1}
                },
                "required":["run_id","registration_key","approval_id"],
                "additionalProperties":false
            }
        }),
    ]
}

fn call_tool(bernard: &Bernard, params: &Value) -> Result<Value, (i64, String)> {
    let object = params
        .as_object()
        .ok_or_else(|| (-32602, "Invalid params".to_string()))?;
    reject_keys(object, &["name", "arguments", "_meta"])?;
    let name = object.get("name").and_then(Value::as_str).unwrap_or("");
    let args = object
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let registration_key = args
        .get("registration_key")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    match name {
        "register_agent" => {
            let mut request: RegisterAgent = serde_json::from_value(args)
                .map_err(|_| (-32602, "Invalid registration arguments".to_string()))?;
            // A Task-launched client may still load instructions pinned to an older Task.
            if let (Ok(root), Ok(space), Ok(task)) = (
                std::env::var("AGENTSPACES_WORKSPACE"),
                std::env::var("AGENTSPACES_SPACE"),
                std::env::var("AGENTSPACES_TASK"),
            ) && (std::fs::canonicalize(root).ok().as_deref() != Some(bernard.root())
                || request.space != space
                || request.task != task)
            {
                return Err((
                    -32602,
                    "Registration conflicts with the workspace or Task selected at client launch"
                        .into(),
                ));
            }
            if request.parent_agent_id.is_none()
                && let Some((provider, id)) = crate::connection::launched_session(bernard)
            {
                if request.provider.as_ref().is_some_and(|v| v != &provider)
                    || request
                        .native_session_ref
                        .as_ref()
                        .is_some_and(|v| v != &id)
                {
                    return Err((
                        -32602,
                        "Registration conflicts with native launch event".into(),
                    ));
                }
                request.provider = Some(provider);
                request.native_session_ref = Some(id);
            }
            // A native client may supply its identity to the MCP child process.
            // Explicit registration metadata takes precedence over inherited context.
            if request.native_session_ref.is_none()
                && request
                    .provider
                    .as_deref()
                    .is_none_or(|provider| provider == "codex")
                && let Ok(session) = std::env::var("CODEX_THREAD_ID")
                && uuid::Uuid::parse_str(&session).is_ok()
            {
                request.native_session_ref = Some(session);
                request.provider = Some("codex".into());
            }
            let grant = std::env::var("AGENTSPACES_TAKEOVER")
                .ok()
                .filter(|_| request.parent_agent_id.is_none());
            match bernard.register_with_grant(request, grant.as_deref()) {
                Ok(registration) => {
                    let result = serde_json::to_value(registration).map_err(|_| {
                        (-32603, "Registration response could not be encoded".into())
                    })?;
                    Ok(tool_result(result, false))
                }
                Err(error) => Ok(tool_error(&error, &registration_key)),
            }
        }
        "report_activity" => {
            let request: ReportActivity = serde_json::from_value(args)
                .map_err(|_| (-32602, "Invalid activity arguments".to_string()))?;
            match bernard.report_activity(request) {
                Ok(report) => Ok(tool_result(
                    serde_json::to_value(report)
                        .map_err(|_| (-32603, "Activity response could not be encoded".into()))?,
                    false,
                )),
                Err(error) => Ok(tool_error(&error, &registration_key)),
            }
        }
        "request_approval" => {
            let request: RequestApproval = serde_json::from_value(args)
                .map_err(|_| (-32602, "Invalid approval request arguments".to_string()))?;
            match bernard.request_approval(request) {
                Ok(approval) => Ok(tool_result(
                    serde_json::to_value(approval)
                        .map_err(|_| (-32603, "Approval response could not be encoded".into()))?,
                    false,
                )),
                Err(error) => Ok(tool_error(&error, &registration_key)),
            }
        }
        "check_approval" => {
            let request: CheckApproval = serde_json::from_value(args)
                .map_err(|_| (-32602, "Invalid approval check arguments".to_string()))?;
            match bernard.check_approval(request) {
                Ok(approval) => Ok(tool_result(
                    serde_json::to_value(approval)
                        .map_err(|_| (-32603, "Approval response could not be encoded".into()))?,
                    false,
                )),
                Err(error) => Ok(tool_error(&error, &registration_key)),
            }
        }
        _ => Ok(tool_error(
            &anyhow::anyhow!("Unknown tool"),
            &registration_key,
        )),
    }
}

fn tool_result(value: Value, is_error: bool) -> Value {
    json!({"content":[{"type":"text","text":value.to_string()}],"isError":is_error,"structuredContent":value})
}

/// A tool error an agent can act on: a stable code, a specific message, whether
/// a retry can succeed, and the next action to take. The registration key is
/// redacted defensively so no credential can be echoed through an error.
fn tool_error(error: &anyhow::Error, registration_key: &str) -> Value {
    let (code, retryable, next) = match error.downcast_ref::<BernardError>() {
        Some(BernardError::Busy) => ("busy", true, "retry the same call"),
        Some(BernardError::Conflict(_)) => (
            "conflict",
            false,
            "read the current state, then retry with fresh values",
        ),
        Some(BernardError::Provisioning(_)) => (
            "provisioning",
            true,
            "retry register_agent with the same registration_key",
        ),
        Some(BernardError::WorkspaceIntegrity(_)) => (
            "integrity",
            false,
            "ask the workspace owner to repair the Agent files",
        ),
        _ => ("invalid", false, "correct the arguments and retry"),
    };
    let message = if registration_key.is_empty() {
        error.to_string()
    } else {
        error
            .to_string()
            .replace(registration_key, "[redacted registration key]")
    };
    json!({
        "content":[{"type":"text","text":format!("{code}: {message} Next: {next}")}],
        "isError":true,
        "structuredContent":{"error":{
            "code":code,
            "message":message.clone(),
            "retryable":retryable,
            "next":next
        }}
    })
}

fn reject_keys(object: &Map<String, Value>, allowed: &[&str]) -> Result<(), (i64, String)> {
    if object.keys().any(|key| !allowed.contains(&key.as_str())) {
        return Err((-32602, "Unexpected parameter".into()));
    }
    Ok(())
}

fn parse_error() -> Value {
    rpc_error(Value::Null, -32700, "Parse error")
}
fn rpc_error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn bounded_reader_drains_oversized_frame_then_reads_next() {
        let input = vec![b'x'; MAX_FRAME_BYTES + 1]
            .into_iter()
            .chain(b"\n{}\n".iter().copied())
            .collect::<Vec<_>>();
        let mut cursor = Cursor::new(input);
        assert!(matches!(
            read_frame(&mut cursor).unwrap(),
            Some(Frame::TooLarge)
        ));
        assert!(
            matches!(read_frame(&mut cursor).unwrap(), Some(Frame::Json(bytes)) if bytes == b"{}")
        );
    }

    #[test]
    fn initialize_negotiates_supported_version_or_servers_preferred_version() {
        for (requested, expected) in [("2025-03-26", "2025-03-26"), ("unknown", "2025-11-25")] {
            let params = json!({"protocolVersion":requested,"capabilities":{},"clientInfo":{"name":"test","version":"1"}});
            let response = initialize(&params).unwrap();
            assert_eq!(response["protocolVersion"], expected);
        }
    }

    #[test]
    fn tool_errors_map_bernard_variants_to_actionable_envelopes() {
        let cases = [
            (BernardError::Busy, "busy", true, "retry the same call"),
            (
                BernardError::Conflict("activity version changed"),
                "conflict",
                false,
                "read the current state, then retry with fresh values",
            ),
            (
                BernardError::Provisioning(anyhow::anyhow!("disk full")),
                "provisioning",
                true,
                "retry register_agent with the same registration_key",
            ),
            (
                BernardError::WorkspaceIntegrity(anyhow::anyhow!("missing file")),
                "integrity",
                false,
                "ask the workspace owner to repair the Agent files",
            ),
        ];
        for (error, code, retryable, next) in cases {
            let envelope = tool_error(&error.into(), "");
            let structured = &envelope["structuredContent"]["error"];
            assert_eq!(structured["code"], code);
            assert_eq!(structured["retryable"], retryable);
            assert_eq!(structured["next"], next);
            assert_eq!(envelope["isError"], true);
            let text = envelope["content"][0]["text"].as_str().unwrap();
            assert!(text.starts_with(&format!("{code}: ")), "{text}");
            assert!(text.ends_with(&format!(" Next: {next}")), "{text}");
            assert!(text.contains(structured["message"].as_str().unwrap()));
        }
    }

    #[test]
    fn generic_tool_errors_are_invalid_and_redact_the_registration_key() {
        let key = "secret-registration-key-0123456789";
        let envelope = tool_error(&anyhow::anyhow!("registration failed for {key}"), key);
        let structured = &envelope["structuredContent"]["error"];
        assert_eq!(structured["code"], "invalid");
        assert_eq!(structured["retryable"], false);
        assert_eq!(structured["next"], "correct the arguments and retry");
        let text = envelope["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("invalid:"));
        assert!(text.contains("[redacted registration key]"));
        assert!(!text.contains(key));
        assert!(!envelope.to_string().contains(key));
    }
}
