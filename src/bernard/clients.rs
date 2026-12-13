//! Read-only native-client transports. They never resume a conversation or call a model.
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver},
    time::Duration,
};

pub const MAX_BYTES: usize = 64 * 1024 * 1024;

pub fn executable(name: &str) -> PathBuf {
    #[cfg(windows)]
    if let Some(paths) = std::env::var_os("PATH") {
        for directory in std::env::split_paths(&paths) {
            let direct = directory.join(format!("{name}.exe"));
            if direct.is_file() {
                return direct;
            }
            let npm = match name {
                "claude" => Some("node_modules/@anthropic-ai/claude-code/bin/claude.exe"),
                "codex" if cfg!(target_arch = "x86_64") => Some(
                    "node_modules/@openai/codex/node_modules/@openai/codex-win32-x64/vendor/x86_64-pc-windows-msvc/bin/codex.exe",
                ),
                _ => None,
            };
            if let Some(path) = npm.map(|n| directory.join(n)).filter(|p| p.is_file()) {
                return path;
            }
            if name == "opencode" {
                let npm = directory.join("node_modules/@opencode/cli/bin/opencode.exe");
                if npm.is_file() {
                    return npm;
                }
            }
        }
    }
    PathBuf::from(name)
}

struct Process(Child);
impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub fn output(name: &str, args: &[&str]) -> Result<Vec<u8>> {
    let mut command = Command::new(executable(name));
    command.args(args);
    background(&mut command);
    let child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| {
            format!("Could not start {name}; install it or add its executable to PATH")
        })?;
    let mut process = Process(child);
    let stdout = process.0.stdout.take().context("Missing client output")?;
    let (sender, receiver) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = stdout.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes);
        let _ = sender.send(result.map(|_| bytes));
    });
    let bytes = receiver
        .recv_timeout(Duration::from_secs(30))
        .context("Client export timed out")??;
    ensure!(bytes.len() <= MAX_BYTES, "Client export exceeds 64 MiB");
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    let status = loop {
        if let Some(status) = process.0.try_wait()? {
            break status;
        }
        ensure!(
            std::time::Instant::now() < deadline,
            "Client did not exit after completing output"
        );
        std::thread::sleep(Duration::from_millis(20));
    };
    ensure!(status.success(), "{name} returned {status}");
    Ok(bytes)
}

pub struct Codex {
    process: Process,
    lines: Receiver<std::io::Result<String>>,
    next_id: u64,
}

impl Codex {
    pub fn start() -> Result<Self> {
        let mut command = Command::new(executable("codex"));
        command.arg("app-server");
        background(&mut command);
        let mut process = Process(
            command
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .context("Could not start codex app-server")?,
        );
        let stdout = process.0.stdout.take().context("Missing Codex output")?;
        let (sender, lines) = mpsc::sync_channel(8);
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            loop {
                let mut line = String::new();
                let result = (&mut reader)
                    .take((MAX_BYTES + 1) as u64)
                    .read_line(&mut line);
                match result {
                    Ok(0) => break,
                    Ok(_) if line.len() <= MAX_BYTES => {
                        if sender.send(Ok(line)).is_err() {
                            break;
                        }
                    }
                    Ok(_) => {
                        let _ = sender
                            .send(Err(std::io::Error::other("Codex response exceeds 64 MiB")));
                        break;
                    }
                    Err(error) => {
                        let _ = sender.send(Err(error));
                        break;
                    }
                }
            }
        });
        let mut client = Self {
            process,
            lines,
            next_id: 0,
        };
        client.call(
            "initialize",
            json!({
                "clientInfo":{"name":"agentspaces_capture","version":"1"},
                "capabilities":{"experimentalApi":true}
            }),
        )?;
        client.send(&json!({"method":"initialized","params":{}}))?;
        Ok(client)
    }

    fn send(&mut self, value: &Value) -> Result<()> {
        let stdin = self
            .process
            .0
            .stdin
            .as_mut()
            .context("Missing Codex stdin")?;
        serde_json::to_writer(&mut *stdin, value)?;
        stdin.write_all(b"\n")?;
        stdin.flush()?;
        Ok(())
    }

    pub fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        self.next_id += 1;
        let id = self.next_id;
        self.send(&json!({"method":method,"id":id,"params":params}))?;
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        loop {
            let line = self
                .lines
                .recv_timeout(deadline.saturating_duration_since(std::time::Instant::now()))
                .context("Codex history request timed out or disconnected")??;
            let value: Value = serde_json::from_str(&line)?;
            if value.get("id").and_then(Value::as_u64) == Some(id) {
                if let Some(error) = value.get("error") {
                    // Error details may contain user text. Keep only the protocol code.
                    bail!("Codex history request failed (code {})", error["code"]);
                }
                return value.get("result").cloned().context("Missing Codex result");
            }
        }
    }
}

fn background(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    #[cfg(not(windows))]
    let _ = command;
}
