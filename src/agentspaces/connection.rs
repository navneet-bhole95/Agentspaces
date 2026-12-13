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
                .arg("-c").arg(r#"mcp_servers.agentspaces.env_vars=["AGENTSPACES_SPACE","AGENTSPACES_TASK","AGENTSPACES_WORKSPACE","AGENTSPACES_TAKEOVER","AGENTSPACES_LAUNCH"]"#);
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
