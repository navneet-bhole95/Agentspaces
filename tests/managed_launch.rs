//! Exercise the actual launcher and MCP process without a model or global client configuration.
use serde_json::{Value, json};
use std::{
    env, fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

const CLI: &str = env!("CARGO_BIN_EXE_agentspaces");
const MODE: &str = "AGENTSPACES_TEST_CLIENT_MODE";

fn main() {
    // Dispatch before setup. Even a misconfigured child must never launch another client.
    if let Ok(mode) = env::var(MODE) {
        if mode == "register" {
            register();
        } else {
            assert_eq!(mode, "skip");
        }
        return;
    }
    if env::args().any(|arg| arg == "--list") {
        println!("managed_launch: test");
        return;
    }
    if env::args()
        .skip(1)
        .any(|arg| !arg.starts_with('-') && !"managed_launch".contains(&arg))
    {
        return;
    }
    for client in ["codex", "claude", "opencode"] {
        exercise(client);
    }
    println!("managed_launch passed for Codex, Claude Code and OpenCode");
}

fn exercise(client: &str) {
    let tmp = tempfile::tempdir().unwrap();
    let bin = tmp.path().join("fake clients");
    let root = tmp.path().join("test workspace");
    let src = tmp.path().join("sample");
    fs::create_dir(&bin).unwrap();
    fs::create_dir(&src).unwrap();
    fs::copy(
        env::current_exe().unwrap(),
        bin.join(format!("{client}{}", env::consts::EXE_SUFFIX)),
    )
    .unwrap();
    for args in [
        &["init", "-q"][..],
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "--allow-empty",
            "-qm",
            "test",
        ],
    ] {
        assert!(
            Command::new("git")
                .current_dir(&src)
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    }
    let cli = || {
        let mut cmd = Command::new(CLI);
        cmd.arg("--workspace")
            .arg(&root)
            .env(
                "OPENCODE_CONFIG_CONTENT",
                r#"{"instructions":["custom.md"]}"#,
            )
            .env_remove("AGENTSPACES_TAKEOVER")
            .env_remove("AGENTSPACES_RESUME");
        cmd
    };
    for args in [
        &["init"][..],
        &["space", "create", "alpha", "--title", "Alpha"],
        &["task", "create", "alpha", "work", "--title", "Work"],
        &[
            "task",
            "attach",
            "alpha",
            "work",
            "app",
            "--from",
            src.to_str().unwrap(),
        ],
    ] {
        let out = cli().args(args).output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let path = env::join_paths(
        std::iter::once(bin).chain(env::split_paths(&env::var_os("PATH").unwrap())),
    )
    .unwrap();
    // A previous registration must never satisfy the next launch.
    for mode in ["register", "skip"] {
        let out = cli()
            .env("PATH", &path)
            .env(MODE, mode)
            .args(["task", "open", "alpha", "work", "--client", client])
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.success(), mode == "register", "{client}: {err}");
        if mode == "skip" {
            assert!(
                err.contains("No confirmed AgentSpaces registration"),
                "{err}"
            );
        }
        assert!(!fs::read_dir(&root).unwrap().any(|e| {
            e.unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".checkin-")
        }));
    }
}

fn register() {
    let args: Vec<_> = env::args().skip(1).collect();
    let exe = env::current_exe().unwrap();
    let name = exe.file_stem().unwrap().to_str().unwrap();
    let root = env::var("AGENTSPACES_WORKSPACE").unwrap();
    let expected = json!([CLI, "--workspace", root.trim_start_matches(r"\\?\"), "mcp"]);
    let command = match name {
        "codex" => {
            let setting = |key: &str| -> Value {
                serde_json::from_str(
                    args.windows(2)
                        .filter(|w| w[0] == "-c")
                        .find_map(|w| w[1].strip_prefix(&format!("mcp_servers.agentspaces.{key}=")))
                        .unwrap(),
                )
                .unwrap()
            };
            let vars = setting("env_vars");
            for key in [
                "AGENTSPACES_SPACE",
                "AGENTSPACES_TASK",
                "AGENTSPACES_WORKSPACE",
                "AGENTSPACES_CHECKIN",
            ] {
                assert!(vars.as_array().unwrap().contains(&json!(key)));
            }
            let mut cmd = setting("args");
            cmd.as_array_mut().unwrap().insert(0, setting("command"));
            cmd
        }
        "claude" => {
            let config: Value = serde_json::from_str(
                &args[args.iter().position(|s| s == "--mcp-config").unwrap() + 1],
            )
            .unwrap();
            let server = &config["mcpServers"]["agentspaces"];
            let mut cmd = server["args"].clone();
            cmd.as_array_mut()
                .unwrap()
                .insert(0, server["command"].clone());
            cmd
        }
        "opencode" => {
            assert!(args.iter().any(|a| a == "--standalone"));
            let config: Value =
                serde_json::from_str(&env::var("OPENCODE_CONFIG_CONTENT").unwrap()).unwrap();
            assert_eq!(config["instructions"][0], "custom.md");
            let task_file = Path::new(config["instructions"][1].as_str().unwrap());
            assert_eq!(
                task_file.canonicalize().unwrap(),
                Path::new(&root)
                    .join("spaces/alpha/tasks/work/AGENTS.md")
                    .canonicalize()
                    .unwrap()
            );
            config["mcp"]["servers"]["agentspaces"]["command"].clone()
        }
        _ => panic!("unexpected fixture name"),
    };
    assert_eq!(
        Path::new(command[0].as_str().unwrap())
            .canonicalize()
            .unwrap(),
        Path::new(CLI).canonicalize().unwrap()
    );
    assert_eq!(
        &command.as_array().unwrap()[1..],
        &expected.as_array().unwrap()[1..]
    );
    assert_eq!(
        env::current_dir().unwrap().canonicalize().unwrap(),
        Path::new(&root)
            .join("spaces/alpha/tasks/work/repos/app")
            .canonicalize()
            .unwrap()
    );
    let mut server = Command::new(command[0].as_str().unwrap())
        .args(
            command
                .as_array()
                .unwrap()
                .iter()
                .skip(1)
                .map(|v| v.as_str().unwrap()),
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = server.stdin.take().unwrap();
    for request in [
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"fixture","version":"1"}}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"register_agent","arguments":{"space":"alpha","task":"work","registration_key":uuid::Uuid::new_v4().to_string(),"activity":"Verify launch"}}}),
    ] {
        writeln!(input, "{request}").unwrap();
    }
    drop(input);
    let out = server.wait_with_output().unwrap();
    assert!(out.status.success());
    let result: Value =
        serde_json::from_str(String::from_utf8_lossy(&out.stdout).lines().last().unwrap()).unwrap();
    let reg = &result["result"]["structuredContent"];
    assert_eq!(reg["order_actions"][0]["action"], "author_draft");
    for field in ["assignment_path", "todo_path", "memory_path"] {
        assert!(
            fs::read_to_string(reg[field].as_str().unwrap())
                .unwrap()
                .contains("<!-- Agent prompt:")
        );
    }
}
