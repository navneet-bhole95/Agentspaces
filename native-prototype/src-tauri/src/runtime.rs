//! Read-only vendor adapters and bounded, app-owned process supervision.
use super::{err, event, id, now, Store};
use rusqlite::{params, Connection};
use serde::Serialize;
use std::{
    io::Read,
    path::Path,
    process::{Command, Stdio},
    sync::{mpsc, Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
use tauri::State;

const OUTPUT_LIMIT: usize = 128 * 1024;
const TURN_TIMEOUT: Duration = Duration::from_secs(180);
#[derive(Serialize, Clone)]
pub struct Diagnostic {
    runtime: String,
    version: String,
    authenticated: bool,
    supported: bool,
    detail: String,
}
#[derive(Serialize)]
pub struct Session {
    id: String,
    agent_id: String,
    repo_id: String,
    runtime: String,
    status: String,
    output: String,
    prompt: String,
    created_at: String,
    finished_at: Option<String>,
}

pub fn init(db: &Connection) -> Result<(), String> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS sessions(id TEXT PRIMARY KEY, agent_id TEXT NOT NULL REFERENCES agents(id), repo_id TEXT NOT NULL REFERENCES repos(id), runtime TEXT NOT NULL, status TEXT NOT NULL, output TEXT NOT NULL, prompt TEXT NOT NULL, created_at TEXT NOT NULL, finished_at TEXT, pid INTEGER);
    UPDATE agents SET status='interrupted' WHERE id IN (SELECT agent_id FROM sessions WHERE status IN ('running','cancelling'));
    UPDATE sessions SET status='interrupted',finished_at=datetime('now'),pid=NULL WHERE status IN ('running','cancelling');").map_err(err)
}
fn binary(runtime: &str) -> Result<&str, String> {
    match runtime {
        "codex" => Ok("codex"),
        "claude" => Ok("claude"),
        _ => Err("Unsupported runtime".into()),
    }
}
fn limited_append(target: &mut String, bytes: &[u8]) {
    target.push_str(&String::from_utf8_lossy(bytes));
    if target.len() > OUTPUT_LIMIT {
        let mut cut = target.len() - OUTPUT_LIMIT;
        while !target.is_char_boundary(cut) {
            cut += 1;
        }
        target.drain(..cut);
    }
}
fn terminate(pid: u32) {
    #[cfg(unix)]
    {
        let _ = Command::new("kill")
            .args(["-KILL", "--", &format!("-{pid}")])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .status();
    }
}
fn process(command: &mut Command) -> Result<std::process::Child, String> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    command.spawn().map_err(err)
}
fn capture(command: &mut Command, timeout: Duration) -> Result<(bool, String), String> {
    let mut child = process(command)?;
    let pid = child.id();
    let (tx, rx) = mpsc::sync_channel(64);
    for mut pipe in [
        Box::new(child.stdout.take().unwrap()) as Box<dyn Read + Send>,
        Box::new(child.stderr.take().unwrap()),
    ] {
        let tx = tx.clone();
        thread::spawn(move || {
            let mut buf = [0; 4096];
            while let Ok(n) = pipe.read(&mut buf) {
                if n == 0 || tx.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
    }
    drop(tx);
    let start = Instant::now();
    let mut output = String::new();
    loop {
        for bytes in rx.try_iter().take(64) {
            limited_append(&mut output, &bytes);
        }
        if let Some(status) = child.try_wait().map_err(err)? {
            // Group descendants must not outlive even a successfully exited leader.
            terminate(pid);
            while let Ok(bytes) = rx.recv_timeout(Duration::from_millis(100)) {
                limited_append(&mut output, &bytes);
            }
            return Ok((status.success(), output));
        }
        if start.elapsed() > timeout {
            terminate(pid);
            let _ = child.wait();
            return Err("CLI command timed out".into());
        }
        thread::sleep(Duration::from_millis(25));
    }
}
fn probe(runtime: &str) -> Diagnostic {
    let mut d = Diagnostic {
        runtime: runtime.into(),
        version: String::new(),
        authenticated: false,
        supported: false,
        detail: String::new(),
    };
    let executable = binary(runtime).unwrap();
    let result = (|| -> Result<(), String> {
        let (ok, version) = capture(
            Command::new(executable).arg("--version"),
            Duration::from_secs(8),
        )?;
        if !ok {
            return Err("CLI version detection failed".into());
        }
        d.version = version.trim().to_string();
        let args = if runtime == "codex" {
            vec!["exec", "--help"]
        } else {
            vec!["--help"]
        };
        let (ok, help) = capture(Command::new(executable).args(args), Duration::from_secs(8))?;
        d.supported = ok
            && if runtime == "codex" {
                help.contains("--sandbox") && help.contains("--json")
            } else {
                help.contains("--restricted")
                    && help.contains("--tools")
                    && help.contains("--strict-mcp-config")
            };
        if !d.supported {
            return Err("Installed CLI lacks required read-only adapter capabilities".into());
        }
        let args = if runtime == "codex" {
            vec!["login", "status"]
        } else {
            vec!["auth", "status"]
        };
        let (ok, auth) = capture(Command::new(executable).args(args), Duration::from_secs(8))?;
        d.authenticated = if runtime == "claude" {
            serde_json::from_str::<serde_json::Value>(&auth)
                .ok()
                .and_then(|v| v["loggedIn"].as_bool())
                .unwrap_or(false)
        } else {
            ok && auth.contains("Logged in")
        };
        d.detail = if d.authenticated {
            "Login detected. Provider connectivity is checked on launch.".into()
        } else {
            "Sign in to this CLI on the host, then check runtimes again.".into()
        };
        Ok(())
    })();
    if let Err(e) = result {
        d.detail = e;
    }
    d
}
#[tauri::command]
pub async fn runtime_diagnostics() -> Result<Vec<Diagnostic>, String> {
    tauri::async_runtime::spawn_blocking(|| vec![probe("codex"), probe("claude")])
        .await
        .map_err(err)
}
fn arguments(runtime: &str, prompt: &str) -> Result<Vec<String>, String> {
    let values = match runtime {
        "codex" => vec![
            "exec",
            "--json",
            "--sandbox",
            "read-only",
            "--color",
            "never",
            "--",
            prompt,
        ],
        "claude" => vec![
            "--print",
            "--output-format",
            "stream-json",
            "--verbose",
            "--restricted",
            "--tools",
            "Read,Glob,Grep",
            "--permission-mode",
            "dontAsk",
            "--strict-mcp-config",
            "--disable-slash-commands",
            "--",
            prompt,
        ],
        _ => return Err("Unsupported runtime".into()),
    };
    Ok(values.into_iter().map(String::from).collect())
}
#[tauri::command]
pub fn list_sessions(s: State<Store>, task_id: String) -> Result<Vec<Session>, String> {
    let db = s.0.lock().map_err(err)?;
    let mut q = db.prepare("SELECT s.id,s.agent_id,s.repo_id,s.runtime,s.status,s.output,s.prompt,s.created_at,s.finished_at FROM sessions s JOIN agents a ON a.id=s.agent_id WHERE a.task_id=?1 ORDER BY s.created_at DESC LIMIT 30").map_err(err)?;
    let rows = q
        .query_map([task_id], |r| {
            Ok(Session {
                id: r.get(0)?,
                agent_id: r.get(1)?,
                repo_id: r.get(2)?,
                runtime: r.get(3)?,
                status: r.get(4)?,
                output: r.get(5)?,
                prompt: r.get(6)?,
                created_at: r.get(7)?,
                finished_at: r.get(8)?,
            })
        })
        .map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}
#[tauri::command]
pub async fn launch_agent(
    s: State<'_, Store>,
    agent_id: String,
    repo_id: String,
    prompt: String,
) -> Result<String, String> {
    if prompt.trim().is_empty() || prompt.len() > 16000 {
        return Err("Assignment must contain 1–16000 bytes".into());
    }
    let db = s.0.clone();
    tauri::async_runtime::spawn_blocking(move || launch(db, agent_id, repo_id, prompt))
        .await
        .map_err(err)?
}
fn launch(
    db: Arc<Mutex<Connection>>,
    agent_id: String,
    repo_id: String,
    prompt: String,
) -> Result<String, String> {
    let (task_id, runtime, path): (String, String, String) = {
        let conn = db.lock().map_err(err)?;
        let active: i64 = conn.query_row("SELECT count(*) FROM sessions WHERE agent_id=?1 AND status IN ('running','cancelling')",[&agent_id],|r|r.get(0)).map_err(err)?;
        if active != 0 {
            return Err("This agent already has an active session".into());
        }
        conn.query_row("SELECT a.task_id,a.runtime,w.path FROM agents a JOIN workspaces w ON a.task_id=w.task_id WHERE a.id=?1 AND w.repo_id=?2", params![agent_id,repo_id], |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(err)?
    };
    let readiness = probe(&runtime);
    if !readiness.supported || !readiness.authenticated {
        return Err(format!("{}: {}", runtime, readiness.detail));
    }
    super::git(Path::new(&path), &["rev-parse", "--show-toplevel"])?;
    let session_id = id();
    let mut conn = db.lock().map_err(err)?;
    let active: i64 = conn.query_row("SELECT count(*) FROM sessions WHERE agent_id=?1 AND status IN ('running','cancelling')",[&agent_id],|r|r.get(0)).map_err(err)?;
    if active != 0 {
        return Err("This agent already has an active session".into());
    }
    let mut child = process(
        Command::new(binary(&runtime)?)
            .args(arguments(&runtime, &prompt)?)
            .current_dir(&path),
    )?;
    let pid = child.id();
    let write = (|| -> Result<(), String> {
        let tx = conn.transaction().map_err(err)?;
        tx.execute(
            "INSERT INTO sessions VALUES (?1,?2,?3,?4,'running','',?5,?6,NULL,?7)",
            params![session_id, agent_id, repo_id, runtime, prompt, now(), pid],
        )
        .map_err(err)?;
        tx.execute(
            "UPDATE agents SET status='running' WHERE id=?1",
            [&agent_id],
        )
        .map_err(err)?;
        event(
            &tx,
            Some(&task_id),
            "session.started",
            &format!("{runtime} · read-only · {session_id}"),
        )?;
        tx.commit().map_err(err)
    })();
    if let Err(e) = write {
        terminate(pid);
        let _ = child.wait();
        return Err(e);
    }
    drop(conn);
    let result_id = session_id.clone();
    thread::spawn(move || {
        let (sender, receiver) = mpsc::sync_channel(64);
        for mut pipe in [
            Box::new(child.stdout.take().unwrap()) as Box<dyn Read + Send>,
            Box::new(child.stderr.take().unwrap()),
        ] {
            let sender = sender.clone();
            thread::spawn(move || {
                let mut buf = [0; 4096];
                while let Ok(n) = pipe.read(&mut buf) {
                    if n == 0 || sender.send(buf[..n].to_vec()).is_err() {
                        break;
                    }
                }
            });
        }
        drop(sender);
        let mut output = String::new();
        let start = Instant::now();
        let mut last_flush = Instant::now();
        let mut failed = false;
        let final_status = loop {
            for bytes in receiver.try_iter().take(64) {
                limited_append(&mut output, &bytes);
            }
            let cancel = db
                .lock()
                .ok()
                .and_then(|c| {
                    c.query_row(
                        "SELECT status FROM sessions WHERE id=?1",
                        [&session_id],
                        |r| r.get::<_, String>(0),
                    )
                    .ok()
                })
                .is_some_and(|v| v == "cancelling");
            if cancel || start.elapsed() > TURN_TIMEOUT {
                terminate(pid);
                let _ = child.wait();
                break if cancel { "cancelled" } else { "timed_out" };
            }
            if let Ok(Some(status)) = child.try_wait() {
                failed = !status.success();
                break if failed { "failed" } else { "completed" };
            }
            if last_flush.elapsed() > Duration::from_millis(200) {
                if let Ok(c) = db.lock() {
                    let _ = c.execute(
                        "UPDATE sessions SET output=?1 WHERE id=?2",
                        params![output, session_id],
                    );
                }
                last_flush = Instant::now();
            }
            thread::sleep(Duration::from_millis(30));
        };
        terminate(pid);
        while let Ok(bytes) = receiver.recv_timeout(Duration::from_millis(100)) {
            limited_append(&mut output, &bytes);
        }
        // Vendor stream error records count as failure even when the process exits zero.
        let stream_error = output.lines().any(|line| {
            serde_json::from_str::<serde_json::Value>(line)
                .ok()
                .is_some_and(|v| {
                    v["is_error"] == true || v["type"] == "error" || v["type"] == "turn.failed"
                })
        });
        let final_status = if final_status == "completed" && (failed || stream_error) {
            "failed"
        } else {
            final_status
        };
        if let Ok(mut conn) = db.lock() {
            if let Ok(tx) = conn.transaction() {
                // Shutdown owns the transition to `interrupted`. Do not let a
                // monitor thread that is still unwinding overwrite that record.
                let current = tx
                    .query_row(
                        "SELECT status FROM sessions WHERE id=?1",
                        [&session_id],
                        |r| r.get::<_, String>(0),
                    )
                    .ok();
                let resolved_status = match current.as_deref() {
                    Some("cancelling") => Some("cancelled"),
                    Some("running") => Some(final_status),
                    _ => None,
                };
                if let Some(status) = resolved_status {
                    let changed = tx.execute(
                        "UPDATE sessions SET status=?1,output=?2,finished_at=?3,pid=NULL WHERE id=?4 AND status IN ('running','cancelling')",
                        params![status, output, now(), session_id],
                    ).unwrap_or(0);
                    if changed == 1 {
                        let _ = tx.execute(
                            "UPDATE agents SET status=?1 WHERE id=?2 AND status='running'",
                            params![status, agent_id],
                        );
                        let _ = event(
                            &tx,
                            Some(&task_id),
                            &format!("session.{status}"),
                            &session_id,
                        );
                    }
                }
                let _ = tx.commit();
            }
        }
    });
    Ok(result_id)
}
#[tauri::command]
pub fn cancel_session(s: State<Store>, session_id: String) -> Result<(), String> {
    let db = s.0.lock().map_err(err)?;
    if db
        .execute(
            "UPDATE sessions SET status='cancelling' WHERE id=?1 AND status='running'",
            [session_id],
        )
        .map_err(err)?
        != 1
    {
        return Err("Session is no longer running".into());
    }
    Ok(())
}
pub fn shutdown(s: &Store) {
    if let Ok(db) = s.0.lock() {
        if let Ok(mut q) = db.prepare(
            "SELECT pid FROM sessions WHERE status IN ('running','cancelling') AND pid IS NOT NULL",
        ) {
            if let Ok(rows) = q.query_map([], |r| r.get::<_, u32>(0)) {
                for pid in rows.flatten() {
                    terminate(pid);
                }
            }
        }
        let _=db.execute("UPDATE sessions SET status='interrupted',finished_at=?1,pid=NULL WHERE status IN ('running','cancelling')",[now()]);
        let _ = db.execute(
            "UPDATE agents SET status='interrupted' WHERE status='running'",
            [],
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn output_is_bounded_and_unicode_safe() {
        let mut text = "界".repeat(OUTPUT_LIMIT);
        limited_append(&mut text, b"END");
        assert!(text.len() <= OUTPUT_LIMIT);
        assert!(text.ends_with("END"));
    }
    #[test]
    fn adapter_policies_do_not_bypass_permissions() {
        let c = arguments("codex", "--dangerously-bypass-approvals-and-sandbox").unwrap();
        assert_eq!(&c[2..4], &["--sandbox", "read-only"]);
        assert_eq!(c[c.len() - 2], "--");
        let a = arguments("claude", "prompt").unwrap();
        assert!(a.contains(&"--restricted".into()));
        assert!(a.contains(&"Read,Glob,Grep".into()));
        assert!(!a.contains(&"bypassPermissions".into()));
        assert!(arguments("other", "prompt").is_err());
    }
    #[cfg(unix)]
    #[test]
    fn capture_times_out_real_process() {
        let t = Instant::now();
        assert!(capture(
            Command::new("sh").args(["-c", "sleep 10"]),
            Duration::from_millis(100)
        )
        .is_err());
        assert!(t.elapsed() < Duration::from_secs(2));
    }
    #[cfg(unix)]
    #[test]
    fn capture_drains_both_pipes() {
        let (ok, text) = capture(
            Command::new("sh").args(["-c", "echo out; echo err >&2"]),
            Duration::from_secs(2),
        )
        .unwrap();
        assert!(ok && text.contains("out") && text.contains("err"));
    }
}

#[cfg(test)]
mod recovery_tests {
    use super::*;
    #[test]
    fn reopening_marks_inflight_sessions_interrupted_without_relaunch() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE agents(id TEXT PRIMARY KEY,status TEXT);CREATE TABLE repos(id TEXT PRIMARY KEY);
        INSERT INTO agents VALUES('agent','running');INSERT INTO repos VALUES('repo');").unwrap();
        init(&db).unwrap();
        db.execute("INSERT INTO sessions VALUES ('session','agent','repo','codex','running','captured output','assignment','start',NULL,12345)",[]).unwrap();
        init(&db).unwrap();
        let (status, output, pid): (String, String, Option<u32>) = db
            .query_row("SELECT status,output,pid FROM sessions", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .unwrap();
        assert_eq!(status, "interrupted");
        assert_eq!(output, "captured output");
        assert_eq!(pid, None);
        assert_eq!(
            db.query_row("SELECT status FROM agents", [], |r| r.get::<_, String>(0))
                .unwrap(),
            "interrupted"
        );
    }
}
