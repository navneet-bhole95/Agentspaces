use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex},
};
use tauri::State;
use uuid::Uuid;

mod runtime;
struct Store(Arc<Mutex<Connection>>);
#[derive(Serialize)]
struct Space {
    id: String,
    name: String,
    created_at: String,
}
#[derive(Serialize)]
struct Repo {
    id: String,
    name: String,
    path: String,
}
#[derive(Serialize)]
struct Task {
    id: String,
    space_id: String,
    title: String,
    status: String,
    created_at: String,
}
#[derive(Serialize)]
struct Workspace {
    repo_id: String,
    repo_name: String,
    path: String,
    branch: String,
    status: String,
    diff: String,
}
#[derive(Serialize)]
struct Agent {
    id: String,
    task_id: String,
    name: String,
    runtime: String,
    status: String,
    created_at: String,
}
#[derive(Serialize)]
struct Approval {
    id: String,
    task_id: String,
    agent_id: Option<String>,
    summary: String,
    revision: String,
    status: String,
    created_at: String,
}
#[derive(Serialize)]
struct Event {
    id: i64,
    task_id: Option<String>,
    kind: String,
    detail: String,
    created_at: String,
}
fn id() -> String {
    Uuid::new_v4().to_string()
}
fn now() -> String {
    chrono::Utc::now().to_rfc3339()
}
fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}
fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(err)?;
    if !output.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}
fn event(db: &Connection, task_id: Option<&str>, kind: &str, detail: &str) -> Result<(), String> {
    db.execute(
        "INSERT INTO events(task_id,kind,detail,created_at) VALUES (?1,?2,?3,?4)",
        params![task_id, kind, detail, now()],
    )
    .map_err(err)?;
    Ok(())
}
fn init() -> Result<Store, String> {
    let dir = std::env::var_os("AGENTSPACES_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let base = std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir);
            base.join(".agentspaces")
        });
    std::fs::create_dir_all(&dir).map_err(err)?;
    let db = Connection::open(dir.join("state.sqlite3")).map_err(err)?;
    db.execute_batch("PRAGMA foreign_keys=ON;PRAGMA journal_mode=WAL;
 CREATE TABLE IF NOT EXISTS spaces(id TEXT PRIMARY KEY,name TEXT NOT NULL,created_at TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS repos(id TEXT PRIMARY KEY,name TEXT NOT NULL,path TEXT NOT NULL UNIQUE);
 CREATE TABLE IF NOT EXISTS tasks(id TEXT PRIMARY KEY,space_id TEXT NOT NULL REFERENCES spaces(id),title TEXT NOT NULL,status TEXT NOT NULL,created_at TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS workspaces(task_id TEXT NOT NULL REFERENCES tasks(id),repo_id TEXT NOT NULL REFERENCES repos(id),path TEXT NOT NULL,branch TEXT NOT NULL,PRIMARY KEY(task_id,repo_id));
 CREATE TABLE IF NOT EXISTS agents(id TEXT PRIMARY KEY,task_id TEXT NOT NULL REFERENCES tasks(id),name TEXT NOT NULL,runtime TEXT NOT NULL,status TEXT NOT NULL,created_at TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS approvals(id TEXT PRIMARY KEY,task_id TEXT NOT NULL REFERENCES tasks(id),agent_id TEXT,summary TEXT NOT NULL,revision TEXT NOT NULL,status TEXT NOT NULL,created_at TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS events(id INTEGER PRIMARY KEY AUTOINCREMENT,task_id TEXT,kind TEXT NOT NULL,detail TEXT NOT NULL,created_at TEXT NOT NULL);").map_err(err)?;
    runtime::init(&db)?;
    Ok(Store(Arc::new(Mutex::new(db))))
}
#[tauri::command]
fn list_spaces(s: State<Store>) -> Result<Vec<Space>, String> {
    let db = s.0.lock().map_err(err)?;
    let mut q = db
        .prepare("SELECT id,name,created_at FROM spaces ORDER BY created_at DESC")
        .map_err(err)?;
    let rows = q
        .query_map([], |r| {
            Ok(Space {
                id: r.get(0)?,
                name: r.get(1)?,
                created_at: r.get(2)?,
            })
        })
        .map_err(err)?;
    let result = rows.collect::<Result<Vec<_>, _>>().map_err(err)?;
    Ok(result)
}
#[tauri::command]
fn create_space(s: State<Store>, name: String) -> Result<Space, String> {
    let name = name.trim().to_string();
    if name.is_empty() || name.len() > 240 {
        return Err("Space name must contain 1–240 bytes".into());
    }
    let db = s.0.lock().map_err(err)?;
    let v = Space {
        id: id(),
        name,
        created_at: now(),
    };
    db.execute(
        "INSERT INTO spaces VALUES (?1,?2,?3)",
        params![v.id, v.name, v.created_at],
    )
    .map_err(err)?;
    event(&db, None, "space.created", &v.name)?;
    Ok(v)
}
#[tauri::command]
fn list_repos(s: State<Store>) -> Result<Vec<Repo>, String> {
    let db = s.0.lock().map_err(err)?;
    let mut q = db
        .prepare("SELECT id,name,path FROM repos ORDER BY name")
        .map_err(err)?;
    let rows = q
        .query_map([], |r| {
            Ok(Repo {
                id: r.get(0)?,
                name: r.get(1)?,
                path: r.get(2)?,
            })
        })
        .map_err(err)?;
    let result = rows.collect::<Result<Vec<_>, _>>().map_err(err)?;
    Ok(result)
}
#[tauri::command]
fn register_repo(s: State<Store>, path: String) -> Result<Repo, String> {
    let canonical = PathBuf::from(&path).canonicalize().map_err(err)?;
    if !canonical.is_dir() {
        return Err("Not a directory".into());
    }
    let root = git(&canonical, &["rev-parse", "--show-toplevel"])?;
    let canonical = PathBuf::from(root).canonicalize().map_err(err)?;
    let path = canonical.to_string_lossy().to_string();
    let name = canonical
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let db = s.0.lock().map_err(err)?;
    if let Some(repo) = db
        .query_row(
            "SELECT id,name,path FROM repos WHERE path=?1",
            [&path],
            |r| {
                Ok(Repo {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    path: r.get(2)?,
                })
            },
        )
        .optional()
        .map_err(err)?
    {
        return Ok(repo);
    }
    let repo = Repo {
        id: id(),
        name,
        path,
    };
    db.execute(
        "INSERT INTO repos VALUES (?1,?2,?3)",
        params![repo.id, repo.name, repo.path],
    )
    .map_err(err)?;
    event(&db, None, "repository.registered", &repo.path)?;
    Ok(repo)
}
#[tauri::command]
fn list_tasks(s: State<Store>, space_id: String) -> Result<Vec<Task>, String> {
    let db = s.0.lock().map_err(err)?;
    let mut q=db.prepare("SELECT id,space_id,title,status,created_at FROM tasks WHERE space_id=?1 ORDER BY created_at DESC").map_err(err)?;
    let rows = q
        .query_map([space_id], |r| {
            Ok(Task {
                id: r.get(0)?,
                space_id: r.get(1)?,
                title: r.get(2)?,
                status: r.get(3)?,
                created_at: r.get(4)?,
            })
        })
        .map_err(err)?;
    let result = rows.collect::<Result<Vec<_>, _>>().map_err(err)?;
    Ok(result)
}
#[tauri::command]
fn create_task(
    s: State<Store>,
    space_id: String,
    title: String,
    repo_ids: Vec<String>,
) -> Result<Task, String> {
    if title.trim().is_empty() || repo_ids.is_empty() {
        return Err("Task title and repositories required".into());
    }
    let mut db = s.0.lock().map_err(err)?;
    let unique: std::collections::HashSet<_> = repo_ids.iter().collect();
    if unique.len() != repo_ids.len() {
        return Err("Duplicate repositories are not allowed".into());
    }
    let mut sources = Vec::new();
    for repo_id in &repo_ids {
        let p: String = db
            .query_row("SELECT path FROM repos WHERE id=?1", [repo_id], |r| {
                r.get(0)
            })
            .map_err(err)?;
        git(Path::new(&p), &["rev-parse", "--verify", "HEAD"])?;
        sources.push(p);
    }
    let task = Task {
        id: id(),
        space_id,
        title,
        status: "planned".into(),
        created_at: now(),
    };
    let root = std::env::var_os("AGENTSPACES_WORKTREES")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("agentspaces-worktrees"));
    std::fs::create_dir_all(&root).map_err(err)?;
    // Git worktree creation is not transactional. Roll back worktrees on any failure.
    let mut made: Vec<(PathBuf, PathBuf, String)> = Vec::new();
    let mut bindings = Vec::new();
    for (repo_id, repo_path) in repo_ids.iter().zip(sources) {
        let source = PathBuf::from(&repo_path);
        let branch = format!("agentspaces/task-{}", &task.id[..8]);
        let dest = root.join(&task.id).join(repo_id);
        if let Err(e) = std::fs::create_dir_all(dest.parent().unwrap()) {
            for (src, path, branch) in made.iter().rev() {
                let p = path.to_string_lossy().to_string();
                let _ = git(src, &["worktree", "remove", "--force", &p]);
                let _ = git(src, &["branch", "-D", branch]);
            }
            return Err(err(e));
        }
        let d = dest.to_string_lossy().to_string();
        match git(&source, &["worktree", "add", "-b", &branch, &d, "HEAD"]) {
            Ok(_) => {
                made.push((source, dest.clone(), branch.clone()));
                bindings.push((repo_id.clone(), d, branch))
            }
            Err(e) => {
                for (src, path, branch) in made.iter().rev() {
                    let p = path.to_string_lossy().to_string();
                    let _ = git(src, &["worktree", "remove", "--force", &p]);
                    let _ = git(src, &["branch", "-D", branch]);
                }
                return Err(e);
            }
        }
    }
    let tx = match db.transaction() {
        Ok(tx) => tx,
        Err(e) => {
            for (src, path, branch) in made.iter().rev() {
                let p = path.to_string_lossy().to_string();
                let _ = git(src, &["worktree", "remove", "--force", &p]);
                let _ = git(src, &["branch", "-D", branch]);
            }
            return Err(err(e));
        }
    };
    let result = (|| -> Result<(), String> {
        tx.execute(
            "INSERT INTO tasks VALUES (?1,?2,?3,?4,?5)",
            params![
                task.id,
                task.space_id,
                task.title,
                task.status,
                task.created_at
            ],
        )
        .map_err(err)?;
        for (repo_id, path, branch) in &bindings {
            tx.execute(
                "INSERT INTO workspaces VALUES (?1,?2,?3,?4)",
                params![task.id, repo_id, path, branch],
            )
            .map_err(err)?;
        }
        event(&tx, Some(&task.id), "task.created", &task.title)?;
        tx.commit().map_err(err)?;
        Ok(())
    })();
    if let Err(e) = result {
        for (src, path, branch) in made.iter().rev() {
            let p = path.to_string_lossy().to_string();
            let _ = git(src, &["worktree", "remove", "--force", &p]);
            let _ = git(src, &["branch", "-D", branch]);
        }
        return Err(e);
    }
    Ok(task)
}
#[tauri::command]
fn task_workspaces(s: State<Store>, task_id: String) -> Result<Vec<Workspace>, String> {
    let db = s.0.lock().map_err(err)?;
    let mut q=db.prepare("SELECT w.repo_id,r.name,w.path,w.branch FROM workspaces w JOIN repos r ON w.repo_id=r.id WHERE w.task_id=?1").map_err(err)?;
    let rows = q
        .query_map([task_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })
        .map_err(err)?;
    let mut out = Vec::new();
    for row in rows {
        let (repo_id, repo_name, path, branch) = row.map_err(err)?;
        let dir = PathBuf::from(&path);
        out.push(Workspace {
            repo_id,
            repo_name,
            path,
            branch,
            status: git(&dir, &["status", "--short"]).unwrap_or_else(|e| e),
            diff: git(&dir, &["diff", "HEAD", "--"]).unwrap_or_else(|e| e),
        })
    }
    Ok(out)
}
#[tauri::command]
fn list_agents(s: State<Store>, task_id: String) -> Result<Vec<Agent>, String> {
    let db = s.0.lock().map_err(err)?;
    let mut q = db
        .prepare("SELECT id,task_id,name,runtime,status,created_at FROM agents WHERE task_id=?1")
        .map_err(err)?;
    let rows = q
        .query_map([task_id], |r| {
            Ok(Agent {
                id: r.get(0)?,
                task_id: r.get(1)?,
                name: r.get(2)?,
                runtime: r.get(3)?,
                status: r.get(4)?,
                created_at: r.get(5)?,
            })
        })
        .map_err(err)?;
    let result = rows.collect::<Result<Vec<_>, _>>().map_err(err)?;
    Ok(result)
}
#[tauri::command]
fn create_agent(
    s: State<Store>,
    task_id: String,
    name: String,
    runtime: String,
) -> Result<Agent, String> {
    let name = name.trim().to_string();
    if name.is_empty() || name.len() > 240 {
        return Err("Agent name must contain 1–240 bytes".into());
    }
    if !["codex", "claude"].contains(&runtime.as_str()) {
        return Err("Unsupported runtime".into());
    }
    let db = s.0.lock().map_err(err)?;
    let a = Agent {
        id: id(),
        task_id,
        name,
        runtime,
        status: "planned".into(),
        created_at: now(),
    };
    db.execute(
        "INSERT INTO agents VALUES (?1,?2,?3,?4,?5,?6)",
        params![a.id, a.task_id, a.name, a.runtime, a.status, a.created_at],
    )
    .map_err(err)?;
    event(&db, Some(&a.task_id), "agent.planned", &a.name)?;
    Ok(a)
}
#[tauri::command]
fn list_approvals(s: State<Store>, task_id: String) -> Result<Vec<Approval>, String> {
    let db = s.0.lock().map_err(err)?;
    let mut q=db.prepare("SELECT id,task_id,agent_id,summary,revision,status,created_at FROM approvals WHERE task_id=?1 ORDER BY created_at DESC").map_err(err)?;
    let rows = q
        .query_map([task_id], |r| {
            Ok(Approval {
                id: r.get(0)?,
                task_id: r.get(1)?,
                agent_id: r.get(2)?,
                summary: r.get(3)?,
                revision: r.get(4)?,
                status: r.get(5)?,
                created_at: r.get(6)?,
            })
        })
        .map_err(err)?;
    let result = rows.collect::<Result<Vec<_>, _>>().map_err(err)?;
    Ok(result)
}
#[tauri::command]
fn request_approval(
    s: State<Store>,
    task_id: String,
    summary: String,
    revision: String,
) -> Result<Approval, String> {
    if summary.trim().is_empty() || revision.trim().is_empty() {
        return Err("Summary and revision required".into());
    }
    let db = s.0.lock().map_err(err)?;
    let a = Approval {
        id: id(),
        task_id,
        agent_id: None,
        summary,
        revision,
        status: "pending".into(),
        created_at: now(),
    };
    db.execute(
        "INSERT INTO approvals VALUES (?1,?2,?3,?4,?5,?6,?7)",
        params![
            a.id,
            a.task_id,
            a.agent_id,
            a.summary,
            a.revision,
            a.status,
            a.created_at
        ],
    )
    .map_err(err)?;
    event(&db, Some(&a.task_id), "approval.requested", &a.summary)?;
    Ok(a)
}
#[tauri::command]
fn resolve_approval(
    s: State<Store>,
    id: String,
    revision: String,
    decision: String,
) -> Result<(), String> {
    if !["approved", "denied"].contains(&decision.as_str()) {
        return Err("Invalid decision".into());
    }
    let mut db = s.0.lock().map_err(err)?;
    let tx = db.transaction().map_err(err)?;
    let task_id: String = tx
        .query_row(
            "SELECT task_id FROM approvals WHERE id=?1 AND revision=?2 AND status='pending'",
            params![&id, &revision],
            |r| r.get(0),
        )
        .map_err(|_| "Approval is stale or no longer pending".to_string())?;
    let changed = tx
        .execute(
            "UPDATE approvals SET status=?1 WHERE id=?2 AND revision=?3 AND status='pending'",
            params![decision, id, revision],
        )
        .map_err(err)?;
    if changed != 1 {
        return Err("Approval no longer pending".into());
    }
    event(
        &tx,
        Some(&task_id),
        "approval.resolved",
        &format!("{}: {}", id, decision),
    )?;
    tx.commit().map_err(err)
}
#[tauri::command]
fn list_events(s: State<Store>, task_id: String) -> Result<Vec<Event>, String> {
    let db = s.0.lock().map_err(err)?;
    let mut q=db.prepare("SELECT id,task_id,kind,detail,created_at FROM events WHERE task_id=?1 ORDER BY id DESC LIMIT 200").map_err(err)?;
    let rows = q
        .query_map([task_id], |r| {
            Ok(Event {
                id: r.get(0)?,
                task_id: r.get(1)?,
                kind: r.get(2)?,
                detail: r.get(3)?,
                created_at: r.get(4)?,
            })
        })
        .map_err(err)?;
    let result = rows.collect::<Result<Vec<_>, _>>().map_err(err)?;
    Ok(result)
}
pub fn run() {
    let store = init().expect("Failed to initialize AgentSpaces storage");
    tauri::Builder::default()
        .manage(store)
        .invoke_handler(tauri::generate_handler![
            list_spaces,
            create_space,
            list_repos,
            register_repo,
            list_tasks,
            create_task,
            task_workspaces,
            list_agents,
            create_agent,
            runtime::launch_agent,
            runtime::list_sessions,
            runtime::cancel_session,
            runtime::runtime_diagnostics,
            list_approvals,
            request_approval,
            resolve_approval,
            list_events
        ])
        .build(tauri::generate_context!())
        .expect("Error building AgentSpaces")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                use tauri::Manager;
                runtime::shutdown(&app.state::<Store>());
            }
        })
}
