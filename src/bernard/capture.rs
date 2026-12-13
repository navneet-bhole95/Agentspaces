//! Run-scoped conversation capture. Only user and assistant text is retained.
use crate::{AgentRow, Bernard, clients, model::now, store};
use anyhow::{Context, Result, bail, ensure};
use rusqlite::{OptionalExtension, params};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader, Read},
    path::Path,
};

#[derive(Debug, Serialize)]
pub struct Message {
    pub source_id: String,
    pub role: String,
    pub content: String,
    pub timestamp: Option<String>,
}

#[derive(Serialize)]
pub struct CaptureStatus {
    pub last_source_id: Option<String>,
    pub last_message_at: Option<String>,
    pub status: String,
    pub detail: Option<String>,
    pub checked_at: Option<i64>,
    pub messages: i64,
    pub rex_session: Option<String>,
    pub rex_block: Option<String>,
    pub rex_status: Option<String>,
    pub rex_checked_at: Option<i64>,
}

fn provider(row: &AgentRow) -> Result<&str> {
    match row.provider.as_deref() {
        Some("codex") => Ok("codex"),
        Some("claude" | "claude-code") => Ok("claude"),
        Some("opencode") => Ok("opencode"),
        _ => bail!("Capture supports codex, claude-code, and opencode"),
    }
}

fn text(content: &Value) -> String {
    if let Some(value) = content.as_str() {
        return value.to_owned();
    }
    content
        .as_array()
        .map(|parts| {
            parts
                .iter()
                .filter(|part| {
                    matches!(
                        part["type"].as_str(),
                        Some("text" | "Text" | "input_text" | "output_text")
                    ) && part["synthetic"] != true
                        && part["ignored"] != true
                })
                .filter_map(|part| part["text"].as_str())
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

fn message(id: &Value, role: &str, content: String, timestamp: &Value) -> Result<Option<Message>> {
    if content.is_empty() {
        return Ok(None);
    }
    ensure!(
        content.len() <= 1024 * 1024,
        "A message exceeds the 1 MiB text limit"
    );
    let source_id = id
        .as_str()
        .filter(|id| !id.is_empty())
        .context("Message has no stable native ID")?;
    Ok(Some(Message {
        source_id: source_id.into(),
        role: role.into(),
        content,
        timestamp: if timestamp.is_null() {
            None
        } else {
            Some(
                timestamp
                    .as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| timestamp.to_string()),
            )
        },
    }))
}

/// Normalize a selected client's export and enforce its native session identity.
pub fn parse_export(provider: &str, session: &str, bytes: &[u8]) -> Result<Vec<Message>> {
    ensure!(bytes.len() <= clients::MAX_BYTES, "Export exceeds 64 MiB");
    let mut messages = Vec::new();
    match provider {
        "codex" => {
            let value: Value = serde_json::from_slice(bytes)?;
            ensure!(
                value["thread"]["id"] == session,
                "Codex export belongs to a different session"
            );
            for turn in value["thread"]["turns"]
                .as_array()
                .context("Codex export has no turns")?
            {
                for item in turn["items"]
                    .as_array()
                    .context("Codex turn has no items")?
                {
                    if let Some(entry) = codex_item(item, &turn["startedAt"])? {
                        messages.push(entry);
                    }
                }
            }
        }
        "claude" | "claude-code" => {
            let source = std::str::from_utf8(bytes)?;
            ensure!(
                source.is_empty() || source.ends_with('\n'),
                "Claude transcript has an incomplete final line; retry after it is flushed"
            );
            for line in source.lines().filter(|line| !line.trim().is_empty()) {
                let value: Value = serde_json::from_str(line)?;
                if let Some(id) = value["sessionId"].as_str() {
                    ensure!(
                        id == session,
                        "Claude transcript belongs to a different session"
                    );
                } else {
                    // Metadata may lack sessionId. Message records must identify their session.
                    ensure!(
                        !matches!(value["type"].as_str(), Some("user" | "assistant")),
                        "Claude message has no session identity"
                    );
                }
                let Some(role @ ("user" | "assistant")) = value["type"].as_str() else {
                    continue;
                };
                // Claude persists the compaction summary and local command UI as user records.
                if value["isCompactSummary"] == true
                    || value["isMeta"] == true
                    || value["message"]["model"] == "<synthetic>"
                {
                    continue;
                }
                let body = text(&value["message"]["content"]);
                if role == "user"
                    && [
                        "<local-command-stdout>",
                        "<local-command-stderr>",
                        "<local-command-caveat>",
                        "<command-name>",
                    ]
                    .iter()
                    .any(|prefix| body.starts_with(prefix))
                {
                    continue;
                }
                if let Some(entry) = message(&value["uuid"], role, body, &value["timestamp"])? {
                    messages.push(entry);
                }
            }
        }
        "opencode" => {
            let value: Value = serde_json::from_slice(bytes)?;
            ensure!(
                value["info"]["id"] == session,
                "OpenCode export belongs to a different session"
            );
            for item in value["messages"]
                .as_array()
                .context("OpenCode export has no messages")?
            {
                // Current v2 exports and the older info/parts export are both accepted.
                let role = item["type"]
                    .as_str()
                    .or_else(|| item["info"]["role"].as_str());
                let Some(role @ ("user" | "assistant")) = role else {
                    continue;
                };
                if item["info"]["summary"] == true
                    || item["summary"] == true
                    || item["synthetic"] == true
                {
                    continue;
                }
                let body = if item.get("parts").is_some() {
                    text(&item["parts"])
                } else if role == "user" {
                    item["text"]
                        .as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| text(&item["content"]))
                } else {
                    text(&item["content"])
                };
                let id = item.get("id").unwrap_or(&item["info"]["id"]);
                ensure!(
                    !redacted(&body, id.as_str().unwrap_or_default()),
                    "OpenCode supplied redacted text. Use a local export without --sanitize"
                );
                let created = &item["time"]["created"];
                if let Some(entry) = message(
                    id,
                    role,
                    body,
                    if created.is_null() {
                        &item["info"]["time"]["created"]
                    } else {
                        created
                    },
                )? {
                    messages.push(entry);
                }
            }
        }
        _ => bail!("Unknown capture provider"),
    }
    Ok(messages)
}

fn codex_item(item: &Value, timestamp: &Value) -> Result<Option<Message>> {
    match item["type"].as_str() {
        Some("userMessage") => message(&item["id"], "user", text(&item["content"]), timestamp),
        Some("agentMessage") => message(
            &item["id"],
            "assistant",
            item["text"].as_str().unwrap_or_default().into(),
            timestamp,
        ),
        _ => Ok(None),
    }
}

// Read the native event stream, never the replacement_history carried by compaction.
// A local rollout can contain many MiB of tool bodies. Bound individual records
// and the captured text, rather than limiting the total length of the session.
fn codex_rollout(session: &str, mut input: impl BufRead) -> Result<Option<Vec<Message>>> {
    let mut line = Vec::new();
    let mut header = false;
    let mut messages = Vec::new();
    let mut total = 0;
    loop {
        line.clear();
        if input
            .by_ref()
            .take(clients::MAX_BYTES as u64 + 1)
            .read_until(b'\n', &mut line)?
            == 0
        {
            break;
        }
        ensure!(
            line.len() <= clients::MAX_BYTES && line.ends_with(b"\n"),
            "Incomplete or oversized Codex event"
        );
        let v: Value = serde_json::from_slice(&line)?;
        let payload = &v["payload"];
        if v["type"] == "session_meta" {
            ensure!(
                payload["id"] == session,
                "Codex rollout belongs to a different thread"
            );
            header = true;
            continue;
        }
        ensure!(header, "Missing Codex session metadata");
        if v["type"] != "event_msg" {
            continue;
        }
        match payload["type"].as_str() {
            // Older rollouts use a different protocol. Read the entire session via RPC.
            Some("user_message" | "agent_message") => return Ok(None),
            Some("item_completed") => {}
            _ => continue,
        }
        let item = &payload["item"];
        let role = match item["type"].as_str() {
            Some("UserMessage") => "user",
            Some("AgentMessage") => "assistant",
            _ => continue,
        };
        if let Some(entry) = message(&item["id"], role, text(&item["content"]), &v["timestamp"])? {
            total += entry.content.len();
            ensure!(
                total <= clients::MAX_BYTES,
                "Codex conversation exceeds 64 MiB"
            );
            messages.push(entry);
        }
    }
    Ok((!messages.is_empty()).then_some(messages))
}

pub(crate) fn verify_session(provider: &str, session: &str) -> Result<()> {
    let history = match provider {
        "codex" => codex_history(session)?,
        "opencode" => parse_export(
            provider,
            session,
            &clients::output("opencode", &["session", "export", session])?,
        )?,
        _ => bail!("Unsupported session provider"),
    };
    ensure!(
        !history.is_empty(),
        "No messages in this session. Check the ID and try again"
    );
    Ok(())
}

fn codex_history(session: &str) -> Result<Vec<Message>> {
    let mut client = clients::Codex::start()?;
    let metadata = client.call(
        "thread/read",
        json!({"threadId":session,"includeTurns":false}),
    )?;
    ensure!(
        metadata["thread"]["id"] == session,
        "Codex returned a different thread"
    );
    if let Some(path) = metadata["thread"]["path"].as_str().map(Path::new)
        && path.is_absolute()
        && path.is_file()
        && let Some(history) = codex_rollout(session, BufReader::new(File::open(path)?))?
    {
        return Ok(history);
    }
    let mut cursor = Value::Null;
    let mut messages = Vec::new();
    let mut bytes = 0;
    for _ in 0..1000 {
        let result = client.call(
            "thread/items/list",
            json!({
                "threadId":session, "cursor":cursor, "limit":100, "sortDirection":"asc"
            }),
        )?;
        for entry in result["data"]
            .as_array()
            .context("Codex returned no items array")?
        {
            if let Some(message) = codex_item(&entry["item"], &entry["startedAtMs"])? {
                bytes += message.content.len();
                ensure!(
                    bytes <= clients::MAX_BYTES,
                    "Codex history exceeds 64 MiB; narrow the captured history"
                );
                messages.push(message);
            }
        }
        let next = result["nextCursor"].clone();
        if next.is_null() {
            return Ok(messages);
        }
        ensure!(
            next != cursor,
            "Codex returned a repeated pagination cursor"
        );
        cursor = next;
    }
    bail!("Codex history exceeded 1000 pages")
}

fn redacted(content: &str, id: &str) -> bool {
    !content.is_empty()
        && content
            .lines()
            .all(|line| line == format!("[redacted:text:{id}]"))
}

// A history source must be cumulative. Older snapshots, partial exports and ID
// rewrites must never be appended as a second copy of the conversation.
fn reconcile(
    tx: &rusqlite::Transaction<'_>,
    run: &str,
    source: &str,
    messages: Vec<Message>,
) -> Result<Vec<Message>> {
    let mut seen = HashMap::new();
    let mut unique: Vec<Message> = Vec::new();
    for msg in messages {
        if let Some(&index) = seen.get(&msg.source_id) {
            let prev: &Message = &unique[index];
            ensure!(
                prev.role == msg.role
                    && (msg.content == prev.content
                        || (msg.role == "assistant" && msg.content.starts_with(&prev.content))),
                "Conflicting copies of a native message"
            );
            unique[index] = msg;
        } else {
            seen.insert(msg.source_id.clone(), unique.len());
            unique.push(msg);
        }
    }
    let mut stmt = tx.prepare(
        "SELECT source_id,role,content FROM transcript_messages WHERE run_id=?1 ORDER BY sequence",
    )?;
    let mut rows = stmt.query([run])?;
    let mut index = 0;
    while let Some(row) = rows.next()? {
        let msg = unique
            .get(index)
            .context("Native history shortened. Retained the last complete snapshot")?;
        ensure!(
            row.get::<_, String>(0)? == msg.source_id && row.get::<_, String>(1)? == msg.role,
            "Native history changed order or IDs at message {}. Retained the last complete snapshot",
            index + 1
        );
        let old = row.get::<_, String>(2)?;
        ensure!(
            msg.content == old
                || (msg.role == "assistant" && msg.content.starts_with(&old))
                || (source == "opencode" && redacted(&old, &msg.source_id)),
            "Native history rewrote message {}. Retained the last complete snapshot",
            index + 1
        );
        index += 1;
    }
    Ok(unique)
}

impl Bernard {
    fn capture_agent(&self, id: &str) -> Result<AgentRow> {
        self.inspect_agent(id)?.context("Agent was not found")
    }

    pub fn capture_status(&self, run: &str) -> Result<CaptureStatus> {
        let connection = store::connect(self.root())?;
        let mut status = connection.query_row(
            "SELECT status,detail,checked_at,rex_session,rex_block,rex_status,rex_checked_at FROM capture_sources WHERE run_id=?1",
            [run], |row| Ok(CaptureStatus {
                last_source_id:None,last_message_at:None,
                status: row.get(0)?, detail: row.get(1)?, checked_at: row.get(2)?,
                rex_session: row.get(3)?, rex_block: row.get(4)?, rex_status:row.get(5)?,
                rex_checked_at:row.get(6)?, messages: 0,
            })).optional()?.unwrap_or(CaptureStatus {
                last_source_id:None,last_message_at:None,
                status:"unavailable".into(), detail:Some("Awaiting first capture sync".into()),
                checked_at:None, messages:0, rex_session:None, rex_block:None,
                rex_status:None, rex_checked_at:None,
            });
        status.messages = connection.query_row(
            "SELECT count(*) FROM transcript_messages WHERE run_id=?1",
            [run],
            |row| row.get(0),
        )?;
        if let Some((id,at))=connection.query_row("SELECT source_id,timestamp FROM transcript_messages WHERE run_id=?1 ORDER BY sequence DESC LIMIT 1",[run],|r|Ok((r.get(0)?,r.get(1)?))).optional()?{
            status.last_source_id=Some(id);
            status.last_message_at=at;
        }
        Ok(status)
    }

    pub fn capture_sync(&self, id: &str, source: Option<&Path>) -> Result<CaptureStatus> {
        let snapshot_started = now()?;
        let row = self.capture_agent(id)?;
        let connection = store::connect(self.root())?;
        let binding: Option<(Option<String>, Option<String>)> = connection
            .query_row(
                "SELECT source_path,source_session FROM capture_sources WHERE run_id=?1",
                [&row.run_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let (saved, source_session) = binding.unwrap_or_default();
        let source = source
            .map(Path::to_path_buf)
            .or_else(|| saved.map(Into::into));
        let result = (|| -> Result<Vec<Message>> {
            let provider = provider(&row)?;
            let session = row
                .native_session_ref
                .as_deref()
                .context("No native session ID was recorded")?;
            if let Some(path) = &source {
                let file =
                    File::open(path).context("Could not open the selected transcript source")?;
                ensure!(
                    file.metadata()?.is_file(),
                    "Transcript source must be a regular file"
                );
                let mut bytes = Vec::new();
                file.take(clients::MAX_BYTES as u64 + 1)
                    .read_to_end(&mut bytes)?;
                parse_export(
                    provider,
                    source_session.as_deref().unwrap_or(session),
                    &bytes,
                )
            } else {
                match provider {
                    "codex" => codex_history(session),
                    "opencode" => {
                        ensure!(!session.starts_with('-'), "Invalid OpenCode session ID");
                        parse_export(
                            provider,
                            session,
                            &clients::output("opencode", &["session", "export", session])?,
                        )
                    }
                    _ => bail!(
                        "Claude capture needs a hook-provided transcript path; use capture claude-hook or sync --source"
                    ),
                }
            }
        })();
        let mut connection = store::connect(self.root())?;
        let transaction = store::write(&mut connection)?;
        let newer: bool = transaction.query_row(
            "SELECT EXISTS(SELECT 1 FROM capture_sources WHERE run_id=?1 AND checked_at>?2)",
            params![row.run_id, snapshot_started],
            |r| r.get(0),
        )?;
        if newer {
            drop(transaction);
            return self.capture_status(&row.run_id);
        }
        // Keep last good messages when a client is temporarily unavailable.
        let retained: i64 = transaction.query_row(
            "SELECT count(*) FROM transcript_messages WHERE run_id=?1",
            [&row.run_id],
            |r| r.get(0),
        )?;
        let result = result
            .and_then(|messages| reconcile(&transaction, &row.run_id, provider(&row)?, messages));
        let status = if result.is_ok() {
            if result.as_ref().is_ok_and(Vec::is_empty) {
                "unavailable"
            } else {
                "available"
            }
        } else if retained > 0 {
            "partial"
        } else {
            "unavailable"
        };
        let detail = match &result {
            Ok(messages) if messages.is_empty() => Some("No conversation text yet".to_owned()),
            Ok(_) => None,
            Err(error) => Some(format!("{error:#}")),
        };
        transaction.execute(
            "INSERT INTO capture_sources(run_id,source_path,status,detail,checked_at) VALUES(?1,?2,?3,?4,?5)
             ON CONFLICT(run_id) DO UPDATE SET
             source_path=CASE WHEN excluded.status='available' THEN excluded.source_path ELSE capture_sources.source_path END,
             status=excluded.status,
             detail=excluded.detail,checked_at=excluded.checked_at",
            params![row.run_id, source.as_ref().map(|p| p.to_string_lossy().into_owned()), status, detail, snapshot_started])?;
        if let Ok(messages) = &result {
            for message in messages {
                transaction.execute(
                    "INSERT INTO transcript_messages(run_id,source_id,role,content,timestamp) VALUES(?1,?2,?3,?4,?5)
                     ON CONFLICT(run_id,source_id) DO UPDATE SET content=excluded.content,timestamp=excluded.timestamp",
                    params![row.run_id, message.source_id, message.role, message.content, message.timestamp])?;
            }
        }
        store::commit(transaction)?;
        result?;
        if let Err(error) = self.export_transcript(&row) {
            connection.execute("UPDATE capture_sources SET status='partial',detail='Database synced but transcript export failed' WHERE run_id=?1 AND checked_at=?2",params![row.run_id,snapshot_started])?;
            return Err(error);
        }
        self.capture_status(&row.run_id)
    }

    fn export_transcript(&self, row: &AgentRow) -> Result<()> {
        use crate::workspace::files;
        use std::io::Write;
        let mut connection = store::connect(self.root())?;
        // Serialize exports with ingestion so an older snapshot cannot replace a newer file.
        let transaction = store::write(&mut connection)?;
        let agent = store::agents::agent(&transaction, &row.agent_id)?;
        let ancestors = store::agents::ancestor_ids(&transaction, &agent)?;
        let mut folder = self
            .root()
            .join("spaces")
            .join(&row.space_slug)
            .join("tasks")
            .join(&row.task_slug)
            .join("agents");
        files::directory(self.root(), &folder, false)?;
        for ancestor in ancestors {
            folder = folder.join(ancestor);
            files::directory(self.root(), &folder, false)?;
            folder = folder.join("subagents");
            files::directory(self.root(), &folder, false)?;
        }
        folder = folder.join(&row.agent_id);
        files::directory(self.root(), &folder, false)?;
        let destination = folder.join("transcript.jsonl");
        files::ordinary_file(self.root(), &destination, true)?;
        let temporary = folder.join(format!(".transcript-{}.tmp", uuid::Uuid::new_v4()));
        let result = (|| -> Result<()> {
            let mut file = std::io::BufWriter::new(
                std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&temporary)?,
            );
            let mut statement = transaction.prepare(
                "WITH history AS (
                    SELECT m.*,
                    row_number() OVER (PARTITION BY r.provider,r.native_session_ref,m.source_id ORDER BY r.sequence DESC) AS latest,
                    min(m.sequence) OVER (PARTITION BY r.provider,r.native_session_ref,m.source_id) AS first_seen,
                    first_value(m.run_id) OVER (PARTITION BY r.provider,r.native_session_ref,m.source_id ORDER BY r.sequence) AS origin_run
                    FROM transcript_messages m JOIN runs r ON r.id=m.run_id WHERE r.agent_id=?1
                ) SELECT source_id,role,content,timestamp,origin_run FROM history WHERE latest=1 ORDER BY first_seen",
            )?;
            let messages = statement.query_map([&row.agent_id], |r| {
                Ok(json!({
                    "source_id":r.get::<_,String>(0)?, "role":r.get::<_,String>(1)?,
                    "content":r.get::<_,String>(2)?, "timestamp":r.get::<_,Option<String>>(3)?,
                    "run_id":r.get::<_,String>(4)?
                }))
            })?;
            for message in messages {
                serde_json::to_writer(&mut file, &message?)?;
                file.write_all(b"\n")?;
            }
            file.flush()?;
            file.get_ref().sync_all()?;
            drop(file);
            std::fs::rename(&temporary, &destination)?;
            Ok(())
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&temporary);
        }
        result?;
        store::commit(transaction)
    }

    pub fn transcript(&self, id: &str, after: i64, limit: usize) -> Result<Value> {
        ensure!(
            (1..=200).contains(&limit) && after >= 0,
            "Use limit 1..200 and a nonnegative cursor"
        );
        let row = self.capture_agent(id)?;
        let connection = store::connect(self.root())?;
        let mut statement = connection.prepare(
            "SELECT sequence,source_id,role,content,timestamp FROM transcript_messages
             WHERE run_id=?1 AND sequence>?2 ORDER BY sequence LIMIT ?3",
        )?;
        let items = statement
            .query_map(params![row.run_id, after, limit as i64], |r| {
                Ok(json!({
                    "cursor":r.get::<_,i64>(0)?, "source_id":r.get::<_,String>(1)?,
                    "role":r.get::<_,String>(2)?, "content":r.get::<_,String>(3)?,
                    "timestamp":r.get::<_,Option<String>>(4)?
                }))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(
            json!({"agent_id":row.agent_id,"run_id":row.run_id,"messages":items,
            "capture":self.capture_status(&row.run_id)?}),
        )
    }

    pub fn claude_hook(&self, id: &str, event: &Value) -> Result<CaptureStatus> {
        let row = self.capture_agent(id)?;
        ensure!(
            provider(&row)? == "claude",
            "Hook target is not a Claude agent"
        );
        let child = event["agent_transcript_path"].as_str();
        let native = if child.is_some() {
            &event["agent_id"]
        } else {
            &event["session_id"]
        };
        ensure!(
            native.as_str() == row.native_session_ref.as_deref(),
            "Hook belongs to another native session"
        );
        let path = child
            .or_else(|| event["transcript_path"].as_str())
            .context("Hook has no transcript path")?;
        ensure!(
            Path::new(path).is_absolute(),
            "Hook transcript path must be absolute"
        );
        let connection = store::connect(self.root())?;
        connection.execute(
            "INSERT INTO capture_sources(run_id,source_path,source_session) VALUES(?1,?2,?3)
             ON CONFLICT(run_id) DO UPDATE SET source_path=excluded.source_path,source_session=excluded.source_session",
            params![row.run_id, path, event["session_id"].as_str().context("Hook has no session ID")?])?;
        self.capture_sync(id, Some(Path::new(path)))
    }

    pub fn claude_hook_agent(
        &self,
        space: &str,
        task: &str,
        event: &Value,
    ) -> Result<Option<String>> {
        let native = if event["agent_transcript_path"].is_string() {
            &event["agent_id"]
        } else {
            &event["session_id"]
        };
        let native = native
            .as_str()
            .context("Hook has no native session identity")?;
        let connection = store::connect(self.root())?;
        let mut statement = connection.prepare(
            "SELECT a.id FROM agents a JOIN runs r ON a.current_run_id=r.id
             JOIN tasks t ON t.id=a.task_id JOIN spaces s ON s.id=t.space_id
             WHERE s.slug=?1 AND t.slug=?2 AND r.native_session_ref=?3
             AND r.provider IN ('claude','claude-code') AND a.archived_at IS NULL
             ORDER BY a.id LIMIT 2",
        )?;
        let ids = statement
            .query_map(params![space, task, native], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        ensure!(
            ids.len() < 2,
            "Multiple registered Agents claim this Claude session"
        );
        Ok(ids.into_iter().next())
    }

    pub fn rex_attach(&self, id: &str, session: &str, block: &str) -> Result<()> {
        ensure!(
            !session.is_empty() && !block.is_empty(),
            "Rex session and block are required"
        );
        let row = self.capture_agent(id)?;
        // Verify the explicitly selected terminal exists before associating it.
        clients::output("rex", &["capture", "-s", session, "-b", block])?;
        let connection = store::connect(self.root())?;
        connection.execute(
            "INSERT INTO capture_sources(run_id,rex_session,rex_block) VALUES(?1,?2,?3)
             ON CONFLICT(run_id) DO UPDATE SET rex_session=excluded.rex_session,rex_block=excluded.rex_block",
            params![row.run_id, session, block])?;
        Ok(())
    }

    pub fn rex_open(&self, id: &str) -> Result<()> {
        let row = self.capture_agent(id)?;
        let status = self.capture_status(&row.run_id)?;
        let session = status.rex_session.context("No Rex session attached")?;
        let block = status.rex_block.context("No Rex block attached")?;
        clients::output("rex", &["focus", "-s", &session, &block])?;
        Ok(())
    }

    /// Consume only explicitly attached Rex terminal status events.
    pub fn rex_event(&self, event: &Value) -> Result<usize> {
        if event["type"] != "session_event" {
            return Ok(0);
        }
        let session = event["payload"]["session_id"]
            .as_str()
            .context("Rex event has no session")?;
        let event = &event["payload"]["event"];
        if event["type"] != "block_event" {
            return Ok(0);
        }
        let block = &event["payload"];
        if block["creator_name"] != "com.superlogical.terminal"
            || block["name"] != "program_status_changed"
        {
            return Ok(0);
        }
        let Some(state) = block["payload"]["record"]["state"].as_str() else {
            return Ok(0);
        };
        ensure!(
            ["idle", "working", "done", "blocked", "error"].contains(&state),
            "Unknown Rex program state"
        );
        let connection = store::connect(self.root())?;
        Ok(connection.execute(
            "UPDATE capture_sources SET rex_status=?1,rex_checked_at=?2 WHERE rex_session=?3 AND rex_block=?4",
            params![state, now()?, session, block["block_id"].as_str().context("Rex event has no block")?])?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rollout_ignores_replacement_history_and_requires_a_complete_event_stream() -> Result<()> {
        let lines = [
            json!({"type":"session_meta","payload":{"id":"native"}}),
            json!({"type":"event_msg","timestamp":"t1","payload":{"type":"item_completed","item":{"type":"UserMessage","id":"u1","content":[{"type":"text","text":"Hi"}]}}}),
            json!({"type":"compacted","payload":{"replacement_history":[{"type":"message","role":"user","content":"Hi"}]}}),
            json!({"type":"response_item","payload":{"type":"message","role":"assistant","content":"not a completed item"}}),
            json!({"type":"event_msg","timestamp":"t2","payload":{"type":"item_completed","item":{"type":"AgentMessage","id":"a","content":[{"type":"Text","text":"Hello"}]}}}),
        ];
        let log = lines.iter().map(|v| format!("{v}\n")).collect::<String>();
        let entries = codex_rollout("native", log.as_bytes())?.unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[1].content, "Hello");
        assert_eq!(entries[1].timestamp.as_deref(), Some("t2"));
        assert!(codex_rollout("wrong", log.as_bytes()).is_err());
        assert!(codex_rollout("native", log.trim_end().as_bytes()).is_err());
        Ok(())
    }
}
