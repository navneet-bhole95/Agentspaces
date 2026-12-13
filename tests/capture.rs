use anyhow::Result;
use bernard::{Bernard, RegisterAgent, capture::parse_export};
use serde_json::{Value, json};
use std::fs;

fn fixture(provider: &str) -> Result<(tempfile::TempDir, Bernard, String)> {
    let dir = tempfile::tempdir()?;
    let tracker = Bernard::init(dir.path())?;
    tracker.create_space("capture", "Capture")?;
    tracker.create_task("capture", "verify", "Verify", false)?;
    let agent = tracker.register_agent(RegisterAgent {
        space: "capture".into(),
        task: "verify".into(),
        activity: "Test capture".into(),
        registration_key: uuid::Uuid::new_v4().to_string(),
        parent_agent_id: None,
        role: None,
        provider: Some(provider.into()),
        surface: Some("test".into()),
        native_session_ref: Some("session-1".into()),
        resume_agent_id: None,
        previous_run_key: None,
    })?;
    Ok((dir, tracker, agent.agent_id))
}

fn claude(id: &str, role: &str, body: Value) -> String {
    json!({"type":role,"uuid":id,"sessionId":"session-1",
        "timestamp":"2026-12-13T10:00:00Z","message":{"content":body}})
    .to_string()
        + "\n"
}

#[test]
fn claude_compaction_replayed_ids_and_repeated_prompts() -> Result<()> {
    let (dir, b, id) = fixture("claude-code")?;
    let path = dir.path().join("test.jsonl");
    let user = claude("u1", "user", json!("Repeat"));
    let body = claude("a1", "assistant", json!("OK"));
    fs::write(&path, format!("{user}{body}"))?;
    b.capture_sync(&id, Some(&path))?;
    let summary = json!({"type":"user","sessionId":"session-1","uuid":"summary","isCompactSummary":true,"message":{"content":"internal summary"}});
    let meta = json!({"type":"user","sessionId":"session-1","uuid":"meta","isMeta":true,"message":{"content":"reminder"}});
    let cmd = claude(
        "cmd",
        "user",
        json!("<command-name>/compact</command-name>"),
    );
    let stdout = claude(
        "out",
        "user",
        json!("<local-command-stdout>Compacted</local-command-stdout>"),
    );
    let second = claude("u2", "user", json!("Repeat"));
    fs::write(
        &path,
        format!("{user}{body}{summary}\n{meta}\n{cmd}{stdout}{user}{body}{second}"),
    )?;
    for _ in 0..2 {
        let status = b.capture_sync(&id, None)?;
        assert_eq!(status.messages, 3);
        assert_eq!(status.last_source_id.as_deref(), Some("u2"));
    }
    let rows = b.transcript(&id, 0, 10)?;
    assert_eq!(rows["messages"][2]["content"], "Repeat");
    Ok(())
}

#[test]
fn truncated_reordered_or_rekeyed_history_is_partial_and_recoverable() -> Result<()> {
    let (dir, b, id) = fixture("codex")?;
    let path = dir.path().join("snapshot.json");
    let u = json!({"id":"u1","type":"userMessage","content":"hello"});
    let alias = json!({"id":"replacement","type":"userMessage","content":"hello"});
    let a = json!({"id":"a1","type":"agentMessage","text":"OK"});
    let save = |items: Value| {
        fs::write(
            &path,
            json!({"thread":{"id":"session-1","turns":[{"items":items}]}}).to_string(),
        )
    };
    save(json!([u, a]))?;
    b.capture_sync(&id, Some(&path))?;
    let first = b.transcript(&id, 0, 10)?["messages"].clone();
    for invalid in [json!([u]), json!([a, u]), json!([alias, a]), json!([])] {
        save(invalid)?;
        assert!(b.capture_sync(&id, None).is_err());
        let r = b.transcript(&id, 0, 10)?;
        assert_eq!(r["capture"]["status"], "partial");
        assert_eq!(r["messages"], first);
    }
    save(json!([u, a, alias]))?;
    assert_eq!(b.capture_sync(&id, None)?.messages, 3);
    Ok(())
}

#[test]
fn opencode_rejects_redactions_and_ignores_compaction_records() -> Result<()> {
    let (dir, b, id) = fixture("opencode")?;
    let path = dir.path().join("export.json");
    let save = |body: &str| {
        fs::write(
            &path,
            json!({"info":{"id":"session-1"},"messages":[
                {"id":"u","type":"user","text":body},
                {"id":"c","type":"compaction","summary":"secret"},
                {"id":"s","type":"synthetic","text":"secret"},
                {"id":"a","type":"assistant","content":[{"type":"text","text":"yes"}]}
            ]})
            .to_string(),
        )
    };
    save("[redacted:text:u]")?;
    assert!(b.capture_sync(&id, Some(&path)).is_err());
    save("hello")?;
    assert_eq!(b.capture_sync(&id, Some(&path))?.messages, 2);
    let db = rusqlite::Connection::open(dir.path().join("state.sqlite3"))?;
    db.execute(
        "UPDATE transcript_messages SET content='[redacted:text:u]' WHERE source_id='u'",
        [],
    )?;
    b.capture_sync(&id, None)?;
    assert_eq!(b.transcript(&id, 0, 5)?["messages"][0]["content"], "hello");
    Ok(())
}

#[test]
fn claude_retry_stream_update_and_failure_preserve_conversation() -> Result<()> {
    let (dir, tracker, id) = fixture("claude-code")?;
    let source = dir.path().join("native.jsonl");
    let user = claude("user-1", "user", json!("Please help"));
    let answer = claude(
        "assistant-1",
        "assistant",
        json!([
            {"type":"thinking","thinking":"private reasoning"},
            {"type":"text","text":"Here is"},
            {"type":"tool_use","name":"shell","input":{"secret":"omit"}},
        ]),
    );
    fs::write(&source, format!("{user}{answer}"))?;
    assert_eq!(tracker.capture_sync(&id, Some(&source))?.messages, 2);
    assert_eq!(tracker.capture_sync(&id, None)?.messages, 2);
    let export = dir
        .path()
        .join("spaces/capture/tasks/verify/agents")
        .join(&id)
        .join("transcript.jsonl");
    assert_eq!(fs::read_to_string(&export)?.lines().count(), 2);
    fs::write(
        &source,
        format!(
            "{user}{}",
            claude("assistant-1", "assistant", json!("Here is the answer"))
        ),
    )?;
    tracker.capture_sync(&id, None)?;
    assert!(fs::read_to_string(&export)?.contains("Here is the answer"));
    let transcript = tracker.transcript(&id, 0, 10)?;
    assert_eq!(transcript["messages"][1]["content"], "Here is the answer");
    let first = transcript["messages"][0]["cursor"].as_i64().unwrap();
    assert_eq!(
        tracker.transcript(&id, first, 10)?["messages"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    fs::write(&source, "unfinished")?;
    assert!(tracker.capture_sync(&id, None).is_err());
    let row = tracker.inspect_agent(&id)?.unwrap();
    assert_eq!(tracker.capture_status(&row.run_id)?.status, "partial");
    assert_eq!(
        tracker.transcript(&id, 0, 10)?["messages"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(!transcript.to_string().contains("private reasoning"));
    assert!(!transcript.to_string().contains("secret"));
    Ok(())
}

#[test]
fn codex_and_both_opencode_formats_preserve_only_conversation_text() -> Result<()> {
    let codex = json!({"thread":{"id":"session-1","turns":[{"items":[
        {"id":"u","type":"userMessage","content":[{"type":"text","text":"Hello"}]},
        {"id":"tool","type":"commandExecution","command":"secret"},
        {"id":"a","type":"agentMessage","text":"Hi"}
    ]}]}});
    let native = json!({"info":{"id":"session-1"},"messages":[
        {"id":"u","type":"user","text":"Hello"},
        {"id":"a","type":"assistant","content":[{"type":"reasoning","text":"secret"},{"type":"text","text":"Hi"}]},
        {"id":"idle","type":"idle"}
    ]});
    let legacy = json!({"info":{"id":"session-1"},"messages":[
        {"info":{"id":"u","role":"user"},"parts":[{"type":"text","text":"Hello"}]},
        {"info":{"id":"a","role":"assistant"},"parts":[{"type":"text","text":"Hi"}]}
    ]});
    for (provider, data) in [("codex", codex), ("opencode", native), ("opencode", legacy)] {
        let messages = parse_export(provider, "session-1", &serde_json::to_vec(&data)?)?;
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].role, "user");
        assert_eq!(messages[1].content, "Hi");
        assert!(parse_export(provider, "wrong", &serde_json::to_vec(&data)?).is_err());
    }
    Ok(())
}

#[test]
fn claude_hooks_reject_other_sessions_and_bind_the_right_file() -> Result<()> {
    let (dir, tracker, id) = fixture("claude-code")?;
    let path = dir.path().join("native.jsonl");
    fs::write(&path, claude("u", "user", json!("Hello")))?;
    assert_eq!(
        tracker.claude_hook_agent("capture", "verify", &json!({"session_id":"session-1"}))?,
        Some(id.clone())
    );
    assert_eq!(
        tracker.claude_hook_agent("capture", "verify", &json!({"session_id":"other"}))?,
        None
    );
    assert!(
        tracker
            .claude_hook(&id, &json!({"session_id":"wrong","transcript_path":path}))
            .is_err()
    );
    assert_eq!(
        tracker
            .claude_hook(
                &id,
                &json!({"session_id":"session-1","transcript_path":path})
            )?
            .messages,
        1
    );
    Ok(())
}

#[test]
fn capture_upgrade_preserves_existing_runs_and_is_repeatable() -> Result<()> {
    let (dir, tracker, id) = fixture("codex")?;
    let connection = rusqlite::Connection::open(dir.path().join("state.sqlite3"))?;
    connection.execute_batch(
        "DROP TABLE task_repositories; DROP TABLE transcript_messages; DROP TABLE capture_sources; PRAGMA user_version=2;",
    )?;
    assert!(Bernard::open(dir.path()).is_err());
    let upgraded = Bernard::init(dir.path())?;
    assert!(upgraded.inspect_agent(&id)?.is_some());
    Bernard::init(dir.path())?;
    drop(tracker);
    Ok(())
}

#[test]
fn new_runs_share_only_messages_from_the_same_native_session() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let tracker = Bernard::init(dir.path())?;
    tracker.create_space("demo", "Demo")?;
    tracker.create_task("demo", "dev", "Dev", false)?;
    let source = dir.path().join("session.json");
    let mut previous = None;
    let mut agent = None;
    for (sid, expected) in [("a", 1), ("a", 1), ("b", 2)] {
        let key = uuid::Uuid::new_v4().to_string();
        let reg = tracker.register_agent(RegisterAgent {
            space: "demo".into(),
            task: "dev".into(),
            activity: "Verify".into(),
            role: None,
            parent_agent_id: None,
            provider: Some("opencode".into()),
            surface: None,
            native_session_ref: Some(sid.into()),
            registration_key: key.clone(),
            resume_agent_id: agent,
            previous_run_key: previous,
        })?;
        fs::write(
            &source,
            json!({"info":{"id":sid},"messages":[{"type":"user","id":"shared-id","text":"Hello"}]})
                .to_string(),
        )?;
        assert_eq!(
            tracker.capture_sync(&reg.agent_id, Some(&source))?.messages,
            1
        );
        assert_eq!(
            fs::read_to_string(reg.agent_path.join("transcript.jsonl"))?
                .lines()
                .count(),
            expected
        );
        previous = Some(key);
        agent = Some(reg.agent_id);
    }
    Ok(())
}

#[test]
fn rex_events_only_update_attached_terminal_observations() -> Result<()> {
    let (dir, tracker, id) = fixture("codex")?;
    let row = tracker.inspect_agent(&id)?.unwrap();
    let connection = rusqlite::Connection::open(dir.path().join("state.sqlite3"))?;
    connection.execute(
        "INSERT INTO capture_sources(run_id,rex_session,rex_block) VALUES(?1,'s','b')",
        [&row.run_id],
    )?;
    let mut event = json!({"type":"session_event","payload":{"session_id":"s",
        "event":{"type":"block_event","payload":{"block_id":"b",
            "creator_name":"com.superlogical.terminal","name":"program_status_changed",
            "payload":{"record":{"state":"working"}}}}}});
    assert_eq!(tracker.rex_event(&event)?, 1);
    assert_eq!(
        tracker.capture_status(&row.run_id)?.rex_status.as_deref(),
        Some("working")
    );
    assert_eq!(tracker.inspect_agent(&id)?.unwrap().status, row.status);
    event["payload"]["session_id"] = json!("other");
    assert_eq!(tracker.rex_event(&event)?, 0);
    Ok(())
}
