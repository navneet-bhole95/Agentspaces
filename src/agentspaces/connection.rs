//! Only affect the launched process. Never edit the developer's global client settings.
use anyhow::{Context, Result, ensure};
use serde_json::json;
use std::{path::Path, process::Command};

fn local(path: &Path) -> Result<String> {
    let path = path.to_str().context("Client path must be UTF-8")?;
    Ok(path.strip_prefix(r"\\?\").unwrap_or(path).to_owned())
}

pub(crate) fn configure(
    cmd: &mut Command,
    client: &str,
    b: &bernard::Bernard,
    space: &str,
    task: &str,
) -> Result<()> {
    let exe = local(&std::env::current_exe()?)?;
    let ws = local(b.root())?;
    let args = ["--workspace", &ws, "mcp"];
    match client {
        "codex" => {
            cmd.arg("-c").arg(format!("mcp_servers.agentspaces.command={}",json!(exe)))
                .arg("-c").arg(format!("mcp_servers.agentspaces.args={}",json!(args)))
                .arg("-c").arg(r#"mcp_servers.agentspaces.env_vars=["AGENTSPACES_SPACE","AGENTSPACES_TASK","AGENTSPACES_WORKSPACE","AGENTSPACES_TAKEOVER","AGENTSPACES_LAUNCH","AGENTSPACES_CHECKIN","AGENTSPACES_RESUME"]"#);
        }
        "claude" => {
            // Claude command hooks run in a shell. Restrict interpolation to ordinary paths and validated slugs.
            ensure!(
                [&exe, &ws].iter().all(|v| v
                    .chars()
                    .all(|c| c.is_alphanumeric() || r" _-.:/\()".contains(c)))
                    && [space, task].iter().all(|s| s
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c))),
                "Use manual Claude hook setup for paths with shell metacharacters"
            );
            let hook = format!(
                r#""{exe}" --workspace "{ws}" capture claude-hook --space {space} --task {task}"#
            );
            let mut hooks = json!({});
            for name in ["SessionStart", "UserPromptSubmit", "Stop", "SubagentStop"] {
                hooks[name] = json!([{"hooks":[{"type":"command","command":hook,"timeout":15}]}]);
            }
            cmd.arg("--mcp-config")
                .arg(json!({"mcpServers":{"agentspaces":{"command":exe,"args":args}}}).to_string())
                .arg("--settings")
                .arg(json!({"hooks":hooks}).to_string());
        }
        "opencode" => {
            let mut config = match std::env::var("OPENCODE_CONFIG_CONTENT") {
                Ok(raw) => serde_json::from_str(&raw).context("Invalid OPENCODE_CONFIG_CONTENT")?,
                Err(_) => json!({}),
            };
            for obj in [&config, &config["mcp"], &config["mcp"]["servers"]] {
                ensure!(
                    obj.is_null() || obj.is_object(),
                    "Expected an OpenCode configuration object"
                );
            }
            // OpenCode stops instruction discovery at the checkout's Git root.
            // Scope the Task instructions to this launch, preserving user entries.
            let task_file = b
                .root()
                .join("spaces")
                .join(space)
                .join("tasks")
                .join(task)
                .join("AGENTS.md");
            let path = local(&task_file)?.replace('\\', "/");
            if config["instructions"].is_null() {
                config["instructions"] = json!([]);
            }
            let instructions = config["instructions"]
                .as_array_mut()
                .context("Expected an OpenCode instructions array")?;
            if !instructions.iter().any(|item| item.as_str() == Some(&path)) {
                instructions.push(json!(path));
            }
            config["mcp"]["servers"]["agentspaces"] =
                json!({"type":"local","command":[exe,"--workspace",ws,"mcp"],"codemode":false});
            cmd.arg("--standalone")
                .env("OPENCODE_CONFIG_CONTENT", config.to_string());
        }
        _ => anyhow::bail!("Unknown client"),
    }
    eprintln!(
        "Register with AgentSpaces in Space {space}, Task {task}. Only link conversations you intend to retain."
    );
    Ok(())
}

// Relay JSON event streams without persisting the client's output. Only the native
// session ID crosses into MCP. A new random filename isolates concurrent launches.
struct SessionFile(std::path::PathBuf);
impl Drop for SessionFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
pub(crate) fn run(cmd: &mut Command, b: &bernard::Bernard) -> Result<std::process::ExitStatus> {
    use std::io::{BufRead, Write};
    let args: Vec<_> = cmd.get_args().map(|v| v.to_string_lossy()).collect();
    let codex = args.iter().any(|s| s == "exec") && args.iter().any(|s| s == "--json");
    let opencode =
        args.iter().any(|s| s == "run") && args.windows(2).any(|v| v == ["--format", "json"]);
    if !codex && !opencode {
        return Ok(cmd.status()?);
    }
    let nonce = uuid::Uuid::new_v4();
    let path = b.root().join(format!(".launch-{nonce}"));
    let mut out = std::fs::File::create_new(&path)?;
    let _guard = SessionFile(path);
    let mut child = cmd
        .env("AGENTSPACES_LAUNCH", nonce.to_string())
        .stdout(std::process::Stdio::piped())
        .spawn()?;
    let mut reader = std::io::BufReader::new(child.stdout.take().context("No client output")?);
    let mut line = Vec::new();
    let mut written = false;
    let mut stdout = std::io::stdout().lock();
    while reader.read_until(b'\n', &mut line)? > 0 {
        if !written && let Ok(v) = serde_json::from_slice::<serde_json::Value>(&line) {
            let id = if codex && v["type"] == "thread.started" {
                v["thread_id"]
                    .as_str()
                    .filter(|id| uuid::Uuid::parse_str(id).is_ok())
            } else if opencode && v["type"] == "step_start" {
                v["sessionID"].as_str().filter(|id| id.starts_with("ses_"))
            } else {
                None
            };
            if let Some(id) = id {
                let provider = if codex { "codex" } else { "opencode" };
                writeln!(out, "{provider} {id}")?;
                written = true;
            }
        }
        let _ = stdout.write_all(&line);
        let _ = stdout.flush();
        line.clear();
    }
    Ok(child.wait()?)
}

pub(crate) fn launched_session(b: &bernard::Bernard) -> Option<(String, String)> {
    let nonce = uuid::Uuid::parse_str(&std::env::var("AGENTSPACES_LAUNCH").ok()?).ok()?;
    let record = std::fs::read_to_string(b.root().join(format!(".launch-{nonce}"))).ok()?;
    let (provider, id) = record.strip_suffix('\n')?.split_once(' ')?;
    Some((provider.to_owned(), id.to_owned()))
}

// A launch-specific receipt prevents unrelated activity from satisfying a
// missing check-in. It carries only public IDs, never a registration key.
pub(crate) struct Checkin {
    receipt: SessionFile,
}
impl Checkin {
    pub fn begin(cmd: &mut Command, b: &bernard::Bernard, resume: Option<&str>) -> Result<Self> {
        let nonce = uuid::Uuid::new_v4();
        cmd.env("AGENTSPACES_CHECKIN", nonce.to_string())
            .env_remove("AGENTSPACES_RESUME");
        if let Some(id) = resume {
            cmd.env("AGENTSPACES_RESUME", id);
        }
        let path = b.root().join(format!(".checkin-{nonce}"));
        std::fs::File::create_new(&path)?;
        Ok(Self {
            receipt: SessionFile(path),
        })
    }
    pub fn verify(
        &self,
        b: &bernard::Bernard,
        space: &str,
        task: &str,
        resume: Option<&str>,
    ) -> Result<bernard::AgentRow> {
        let data = std::fs::read_to_string(&self.receipt.0)?;
        let (agent,run)=data.split_once(' ').context("No confirmed AgentSpaces registration for this launch. Reconnect, call register_agent and resolve any resume choice before working.")?;
        let row = b
            .inspect_agent(agent)?
            .context("Agent is no longer visible")?;
        ensure!(
            row.space_slug == space
                && row.task_slug == task
                && row.run_id == run
                && resume.is_none_or(|id| id == agent),
            "Registration does not match the launched Task or current Run"
        );
        Ok(row)
    }
}

pub(crate) fn expected_agent(b: &bernard::Bernard) -> Result<Option<String>> {
    if let Ok(id) = std::env::var("AGENTSPACES_RESUME") {
        return Ok(Some(id));
    }
    let Ok(nonce) = std::env::var("AGENTSPACES_CHECKIN") else {
        return Ok(None);
    };
    let path = b
        .root()
        .join(format!(".checkin-{}", uuid::Uuid::parse_str(&nonce)?));
    ensure!(
        std::fs::symlink_metadata(&path)?.is_file(),
        "Invalid launch receipt"
    );
    let receipt = std::fs::read_to_string(path)?;
    Ok(receipt.split_once(' ').map(|(agent, _)| agent.to_string()))
}

pub(crate) fn acknowledge(b: &bernard::Bernard, r: &bernard::Registration) -> Result<()> {
    use std::io::Write;
    let Ok(nonce) = std::env::var("AGENTSPACES_CHECKIN") else {
        return Ok(());
    };
    let expected = std::env::var("AGENTSPACES_RESUME").ok();
    if r.parent_agent_id.is_some() && expected.as_ref() != Some(&r.agent_id) {
        return Ok(());
    }
    let path = b
        .root()
        .join(format!(".checkin-{}", uuid::Uuid::parse_str(&nonce)?));
    let value = format!("{} {}", r.agent_id, r.run_id);
    let metadata = std::fs::symlink_metadata(&path)?;
    ensure!(metadata.is_file(), "Invalid check-in file");
    let previous = std::fs::read_to_string(&path)?;
    if previous.is_empty() {
        std::fs::OpenOptions::new()
            .write(true)
            .open(path)?
            .write_all(value.as_bytes())?;
    } else {
        ensure!(
            previous == value,
            "Another Run already checked in on this launch"
        );
    }
    Ok(())
}
