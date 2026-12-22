use std::env;
use std::io::{self, IsTerminal};
use std::path::PathBuf;

use anyhow::{Context, Result};
use bernard::{ApprovalDecision, Bernard};
use clap::{Parser, Subcommand, ValueEnum};
use serde::Serialize;

use crate::{mcp, terminal};

#[derive(Parser)]
#[command(version, about = "Track coding agents, Tasks, and approvals")]
pub struct Cli {
    /// Local workspace directory.
    #[arg(long, global = true, value_name = "PATH")]
    workspace: Option<PathBuf>,
    /// Compatibility flag. Managed clients now always connect to Bernard.
    #[arg(long, global = true)]
    connect: bool,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Install the Windows CLI on your user PATH. Pass --workspace to remember a custom workspace.
    #[cfg(windows)]
    Install,
    /// Initialize an AgentSpaces workspace.
    Init,
    /// Create a Space.
    Space {
        #[command(subcommand)]
        command: SpaceCommand,
    },
    /// Create a Task in a Space.
    Task {
        #[command(subcommand)]
        command: TaskCommand,
    },
    /// Inspect an Agent and its current Run.
    Agent {
        #[command(subcommand)]
        command: AgentCommand,
    },
    /// Inspect and resolve local approval requests.
    Approval {
        #[command(subcommand)]
        command: ApprovalCommand,
    },
    /// Print the tracker overview.
    Overview {
        #[arg(long)]
        json: bool,
    },
    /// Serve AgentSpaces tools over MCP stdio.
    Mcp,
    /// Synchronize native conversation text or attach an optional Rex terminal.
    Capture {
        #[command(subcommand)]
        command: CaptureCommand,
    },
}

#[derive(Subcommand)]
enum SpaceCommand {
    Create {
        slug: String,
        #[arg(long)]
        title: Option<String>,
    },
}

#[derive(Subcommand)]
enum TaskCommand {
    /// Clone and register a Git URL, or attach a local checkout by name.
    Attach {
        space: String,
        task: String,
        /// HTTPS or SSH repository URL, or a checkout name when using --from.
        repository: String,
        /// Override the name inferred from the URL.
        #[arg(long, conflicts_with = "from")]
        name: Option<String>,
        /// Clone a local repository or Git URL under the specified checkout name.
        #[arg(long)]
        from: Option<PathBuf>,
    },
    /// List the Task's registered checkouts.
    Repos { space: String, task: String },
    /// Safely remove a repository registration from this Task.
    Detach {
        space: String,
        task: String,
        name: String,
        /// Move a clean, published checkout to workspace recovery (never purges files).
        #[arg(long)]
        delete: bool,
        /// Detach even when the checkout has uncommitted work.
        #[arg(long)]
        force: bool,
    },
    /// Print the checkout path or start a native client in that directory.
    Open {
        space: String,
        task: String,
        #[arg(long)]
        repo: Option<String>,
        #[arg(long, value_parser=["codex","claude","opencode"])]
        client: Option<String>,
        /// Native client arguments after -- (e.g. -- exec for Codex).
        #[arg(last = true, requires = "client")]
        args: Vec<String>,
    },
    Create {
        space: String,
        slug: String,
        #[arg(long)]
        title: Option<String>,
        /// Create a repo-free planning Task.
        #[arg(long)]
        discovery: bool,
    },
    /// Inventory committed files and list gaps in Order evidence.
    OrderScan {
        space: String,
        task: String,
        repository: String,
        #[arg(long, default_value_t = 0)]
        offset: usize,
    },
    /// Return numbered committed source lines and record which range was served.
    OrderRead {
        space: String,
        task: String,
        repository: String,
        citation: String,
        #[arg(long)]
        agent: Option<String>,
    },
    /// Verify coverage and check every layered Order rule against recorded source.
    OrderCheck {
        space: String,
        task: String,
        repository: String,
    },
    /// Resolve all three Order layers for an existing or planned repository-relative file.
    OrderFor {
        space: String,
        task: String,
        repository: String,
        file: String,
        /// Allow the author to preview unapproved rules.
        #[arg(long)]
        draft: bool,
    },
    /// Inspect the current checkout's automatically maintained structural index.
    Graph {
        space: String,
        task: String,
        repository: String,
        #[arg(long, default_value = "")]
        search: String,
        #[arg(long, default_value_t = 80)]
        limit: usize,
        #[arg(long, value_enum, default_value = "raw")]
        mode: bernard::index::Mode,
        #[arg(long, default_value_t = 1)]
        depth: usize,
        #[arg(long, default_value_t = 0)]
        offset: usize,
    },
    /// Share a reviewed product flow with matching checkouts of this repository.
    ShareFlow {
        space: String,
        task: String,
        repository: String,
        id: String,
        revision: i64,
        #[arg(long, default_value_t = 0)]
        expected_shared: i64,
    },
    /// Calculate a handoff from a JSON file with previous and current Task graphs.
    GraphHandoff { graph: PathBuf },
}

#[derive(Subcommand)]
enum AgentCommand {
    /// Supply a missing native ID after checking it in your client. Existing bindings cannot be replaced.
    Link { id: String, session: String },
    /// Launch a fresh client with one owner-authorized continuation of an existing Agent.
    Takeover {
        id: String,
        #[arg(long,value_parser=["codex","claude","opencode"])]
        client: String,
        #[arg(long)]
        repo: Option<String>,
        #[arg(last = true)]
        args: Vec<String>,
    },
    /// Refresh assigned Order steps and agent note requirements.
    Workflow { id: String },
    /// Validate the three agent files without changing Run state.
    Check { id: String },
    /// Record owner-verified completion when the client could not report its final state.
    Finish {
        id: String,
        #[arg(long)]
        summary: String,
    },
    Inspect {
        id: String,
        #[arg(long)]
        json: bool,
    },
    /// Continue this Agent's native client session. Accepts an eight-character Agent ID.
    Resume {
        id: String,
        /// Select a checkout when the Task contains multiple repositories.
        #[arg(long)]
        repo: Option<String>,
        /// Show the command without starting the client.
        #[arg(long)]
        print: bool,
    },
    /// Read captured user and assistant messages for the current Run.
    Transcript {
        id: String,
        #[arg(long, default_value_t = 0)]
        after: i64,
        #[arg(long, default_value_t = 50)]
        limit: usize,
    },
    /// Archive an Agent so it leaves the overview while its notes and
    /// captured transcript remain on disk. Owner command.
    Archive {
        id: String,
        /// Archive even while the Agent's Run reports working.
        #[arg(long)]
        force: bool,
    },
}

#[derive(Subcommand)]
enum CaptureCommand {
    Sync {
        id: String,
        #[arg(long)]
        source: Option<PathBuf>,
    },
    Status {
        id: String,
    },
    /// Poll registered sessions, including transcript files already bound by a Claude hook.
    Watch {
        #[arg(long, default_value_t = 15)]
        interval: u64,
        #[arg(long)]
        once: bool,
    },
    /// Read a Claude Code hook event from standard input for an existing registered Agent.
    ClaudeHook {
        id: Option<String>,
        #[arg(long, requires = "task")]
        space: Option<String>,
        #[arg(long, requires = "space")]
        task: Option<String>,
    },
    RexAttach {
        id: String,
        #[arg(long)]
        session: String,
        #[arg(long)]
        block: String,
    },
    RexOpen {
        id: String,
    },
    /// Consume 'rex events --all --json' output on standard input.
    RexEvents,
}

#[derive(Subcommand)]
enum ApprovalCommand {
    List {
        #[arg(long)]
        json: bool,
    },
    Decide {
        id: String,
        decision: DecisionArgument,
        #[arg(long)]
        reason: Option<String>,
    },
}

#[derive(Clone, ValueEnum)]
enum DecisionArgument {
    Approve,
    Reject,
}

impl Cli {
    pub fn run(self) -> Result<()> {
        if let Some(Command::Task {
            command: TaskCommand::GraphHandoff { graph },
        }) = &self.command
        {
            let input = std::fs::read(graph)
                .with_context(|| format!("Could not read graph {}", graph.display()))?;
            let graph: bernard::graph::Graph = serde_json::from_slice(&input)?;
            return print_json(&graph.handoff()?);
        }
        #[cfg(windows)]
        if matches!(self.command, Some(Command::Install)) {
            let root = match &self.workspace {
                Some(path) => env::current_dir()?.join(path),
                None => env::var_os("AGENTSPACES_WORKSPACE")
                    .filter(|v| !v.is_empty())
                    .map(PathBuf::from)
                    .map(Ok)
                    .unwrap_or_else(default_workspace)?,
            };
            anyhow::ensure!(root.is_absolute(), "Choose an absolute workspace path");
            let tracker = if root.join("state.sqlite3").exists() {
                Bernard::open(&root)?
            } else {
                Bernard::init(&root)?
            };
            crate::install::run(self.workspace.as_ref().map(|_| root.as_path()))?;
            println!("Workspace ready: {}", tracker.root().display());
            println!("Open a new terminal and run agentspaces");
            return Ok(());
        }
        let root = match self.workspace.or_else(|| {
            env::var_os("AGENTSPACES_WORKSPACE")
                .filter(|p| !p.is_empty())
                .map(PathBuf::from)
        }) {
            Some(path) => path,
            None => default_workspace()?,
        };

        if matches!(self.command, Some(Command::Init)) {
            let tracker = Bernard::init(&root)?;
            println!("Workspace ready: {}", tracker.root().display());
            return Ok(());
        }

        let tracker = Bernard::open(&root).with_context(|| {
            format!(
                "Could not open workspace {}. Run agentspaces init to initialize a new workspace.",
                root.display()
            )
        })?;
        match self.command {
            None if io::stdin().is_terminal() && io::stdout().is_terminal() => {
                terminal::run(&tracker)
            }
            None | Some(Command::Overview { json: false }) => terminal::print_overview(&tracker),
            Some(Command::Overview { json: true }) => print_json(&tracker.overview()?),
            Some(Command::Task {
                command:
                    TaskCommand::Attach {
                        space,
                        task,
                        repository,
                        name,
                        from,
                    },
            }) => {
                let looks_remote = |v: &str| v.contains("://") || v.starts_with("git@");
                let repo = if let Some(url) = from
                    .as_ref()
                    .and_then(|v| v.to_str())
                    .filter(|v| looks_remote(v))
                {
                    tracker.attach_remote(&space, &task, url, Some(&repository))?
                } else if looks_remote(&repository) || name.is_some() {
                    anyhow::ensure!(from.is_none(), "Use just one repository source");
                    tracker.attach_remote(&space, &task, &repository, name.as_deref())?
                } else {
                    tracker.attach_repository(&space, &task, &repository, from.as_deref())?
                };
                print_json(&repo)
            }
            Some(Command::Task {
                command:
                    TaskCommand::Detach {
                        space,
                        task,
                        name,
                        delete,
                        force,
                    },
            }) => print_json(&tracker.detach_repository(&space, &task, &name, delete, force)?),
            Some(Command::Task {
                command:
                    TaskCommand::Graph {
                        space,
                        task,
                        repository,
                        search,
                        limit,
                        mode,
                        depth,
                        offset,
                    },
            }) => print_json(&tracker.query_graph(
                &space,
                &task,
                &repository,
                &bernard::index::Query {
                    search,
                    limit,
                    mode,
                    depth,
                    offset,
                },
            )?),
            Some(Command::Task {
                command:
                    TaskCommand::ShareFlow {
                        space,
                        task,
                        repository,
                        id,
                        revision,
                        expected_shared,
                    },
            }) => print_json(&tracker.share_flow(
                &space,
                &task,
                &repository,
                &id,
                revision,
                expected_shared,
            )?),
            Some(Command::Task {
                command:
                    TaskCommand::OrderScan {
                        space,
                        task,
                        repository,
                        offset,
                    },
            }) => print_json(&tracker.order_scan(&space, &task, &repository, offset)?),
            Some(Command::Task {
                command:
                    TaskCommand::OrderRead {
                        space,
                        task,
                        repository,
                        citation,
                        agent,
                    },
            }) => print_json(&tracker.order_read(
                &space,
                &task,
                &repository,
                &citation,
                agent.as_deref(),
            )?),
            Some(Command::Task {
                command:
                    TaskCommand::OrderCheck {
                        space,
                        task,
                        repository,
                    },
            }) => print_json(&tracker.order_check(&space, &task, &repository)?),
            Some(Command::Task {
                command:
                    TaskCommand::OrderFor {
                        space,
                        task,
                        repository,
                        file,
                        draft,
                    },
            }) => print_json(&tracker.order_for(&space, &task, &repository, &file, draft)?),
            Some(Command::Task {
                command: TaskCommand::Repos { space, task },
            }) => print_json(&tracker.task_repositories(&space, &task)?),
            Some(Command::Task {
                command:
                    TaskCommand::Open {
                        space,
                        task,
                        repo,
                        client,
                        args,
                    },
            }) => {
                let path = tracker
                    .select_checkout(&space, &task, repo.as_deref())?
                    .context("No attached checkout. Use task attach first")?;
                if let Some(client) = client {
                    let mut command =
                        std::process::Command::new(bernard::clients::executable(&client));
                    command.current_dir(&path);
                    crate::connection::configure(&mut command, &client, &tracker, &space, &task)?;
                    command.args(args);
                    launch(&tracker, &mut command, &space, &task, None)?;
                } else {
                    println!("{}", path.display());
                }
                Ok(())
            }
            Some(Command::Space {
                command: SpaceCommand::Create { slug, title },
            }) => print_json(&tracker.create_space(&slug, title.as_deref().unwrap_or(&slug))?),
            Some(Command::Task {
                command:
                    TaskCommand::Create {
                        space,
                        slug,
                        title,
                        discovery,
                    },
            }) => print_json(&tracker.create_task(
                &space,
                &slug,
                title.as_deref().unwrap_or(&slug),
                discovery,
            )?),
            Some(Command::Agent {
                command: AgentCommand::Transcript { id, after, limit },
            }) => print_json(&tracker.transcript(&id, after, limit)?),
            Some(Command::Agent {
                command: AgentCommand::Archive { id, force },
            }) => {
                let row = tracker.archive_agent(&id, force)?;
                let folder = tracker
                    .root()
                    .join("spaces")
                    .join(&row.space_slug)
                    .join("tasks")
                    .join(&row.task_slug)
                    .join("agents")
                    .join(&row.agent_id);
                println!(
                    "Archived {} ({}). Notes and transcript remain at {}",
                    row.agent_id,
                    row.status,
                    folder.display()
                );
                Ok(())
            }
            Some(Command::Capture { command }) => match command {
                CaptureCommand::Sync { id, source } => {
                    print_json(&tracker.capture_sync(&id, source.as_deref())?)
                }
                CaptureCommand::Status { id } => {
                    let row = tracker.inspect_agent(&id)?.context("Agent was not found")?;
                    print_json(&tracker.capture_status(&row.run_id)?)
                }
                CaptureCommand::Watch { interval, once } => {
                    anyhow::ensure!(
                        interval >= 5,
                        "Capture interval must be at least five seconds"
                    );
                    loop {
                        for row in tracker.overview()? {
                            if matches!(
                                row.provider.as_deref(),
                                Some("codex" | "opencode" | "claude" | "claude-code")
                            ) && row.native_session_ref.is_some()
                            {
                                match tracker.capture_sync(&row.agent_id, None) {
                                    Ok(status) => print_json(
                                        &serde_json::json!({"agent_id":row.agent_id,"capture":status}),
                                    )?,
                                    Err(error) => {
                                        eprintln!("Capture {}: {error:#}", &row.agent_id[..8])
                                    }
                                }
                            }
                        }
                        if once {
                            return Ok(());
                        }
                        std::thread::sleep(std::time::Duration::from_secs(interval));
                    }
                }
                CaptureCommand::ClaudeHook { id, space, task } => {
                    use std::io::Read;
                    let mut bytes = Vec::new();
                    io::stdin().take(65537).read_to_end(&mut bytes)?;
                    anyhow::ensure!(bytes.len() <= 65536, "Hook event exceeds 64 KiB");
                    let event = serde_json::from_slice(&bytes)?;
                    let id = match id {
                        Some(id) => Some(id),
                        None => {
                            let space =
                                space.context("Supply an Agent ID or --space and --task")?;
                            let task = task.context("Supply --task")?;
                            tracker.claude_hook_agent(&space, &task, &event)?
                        }
                    };
                    // SessionStart may run before registration. Later hooks bind the transcript.
                    match id {
                        Some(id) => print_json(&tracker.claude_hook(&id, &event)?),
                        None => {
                            if matches!(
                                event["hook_event_name"].as_str(),
                                Some("SessionStart" | "UserPromptSubmit")
                            ) {
                                print_json(&serde_json::json!({
                                    "hookSpecificOutput":{
                                        "hookEventName":event["hook_event_name"],
                                        "additionalContext":format!(
                                            "AgentSpaces capture is awaiting registration. Register with provider claude-code and native_session_ref {}.",
                                            event["session_id"].as_str().unwrap_or_default())
                                    }
                                }))
                            } else {
                                print_json(&serde_json::json!({"capture":"awaiting_registration"}))
                            }
                        }
                    }
                }
                CaptureCommand::RexAttach { id, session, block } => {
                    tracker.rex_attach(&id, &session, &block)?;
                    print_json(&serde_json::json!({"attached":true}))
                }
                CaptureCommand::RexOpen { id } => tracker.rex_open(&id),
                CaptureCommand::RexEvents => {
                    use std::io::{BufRead, Read};
                    let mut input = io::stdin().lock();
                    loop {
                        let mut line = String::new();
                        if input.by_ref().take(65537).read_line(&mut line)? == 0 {
                            break;
                        }
                        anyhow::ensure!(line.len() <= 65536, "Rex event exceeds 64 KiB");
                        tracker.rex_event(&serde_json::from_str(&line)?)?;
                    }
                    Ok(())
                }
            },
            Some(Command::Agent {
                command: AgentCommand::Link { id, session },
            }) => {
                tracker.link_session(&id, &session)?;
                print_json(&tracker.capture_sync(&id, None)?)
            }
            Some(Command::Agent {
                command: AgentCommand::Workflow { id },
            }) => print_json(&tracker.agent_workflow(&id)?),
            Some(Command::Agent {
                command: AgentCommand::Check { id },
            }) => {
                tracker.check_documents(&id)?;
                println!("Agent documents ready for completion");
                Ok(())
            }
            Some(Command::Agent {
                command: AgentCommand::Finish { id, summary },
            }) => print_json(&tracker.finish_agent(&id, &summary)?),
            Some(Command::Agent {
                command:
                    AgentCommand::Takeover {
                        id,
                        client,
                        repo,
                        args,
                    },
            }) => {
                let row = tracker.inspect_agent(&id)?.context("Agent not found")?;
                let path = tracker
                    .select_checkout(&row.space_slug, &row.task_slug, repo.as_deref())?
                    .unwrap_or_else(|| {
                        tracker
                            .root()
                            .join("spaces")
                            .join(&row.space_slug)
                            .join("tasks")
                            .join(&row.task_slug)
                    });
                let mut command = std::process::Command::new(bernard::clients::executable(&client));
                crate::connection::configure(
                    &mut command,
                    &client,
                    &tracker,
                    &row.space_slug,
                    &row.task_slug,
                )?;
                let grant = tracker.issue_takeover(&row.agent_id, &client)?;
                command
                    .current_dir(path)
                    .args(args)
                    .env("AGENTSPACES_TAKEOVER", &grant);
                eprintln!(
                    "Register within ten minutes using resume_agent_id {} with a fresh key and your new native session. Read Assignment, TODO and Memory before continuing.",
                    row.agent_id
                );
                let result = launch(
                    &tracker,
                    &mut command,
                    &row.space_slug,
                    &row.task_slug,
                    None,
                );
                tracker.revoke_takeover(&grant)?;
                result?;
                let latest = tracker
                    .inspect_agent(&row.agent_id)?
                    .context("Agent no longer visible")?;
                anyhow::ensure!(
                    latest.run_id != row.run_id,
                    "No takeover occurred. Ensure MCP inherits AGENTSPACES_TAKEOVER"
                );
                Ok(())
            }
            Some(Command::Agent {
                command: AgentCommand::Resume { id, print, repo },
            }) => {
                let row = tracker.inspect_agent(&id)?.context("Agent was not found")?;
                let session = row
                    .native_session_ref
                    .context("No native session ID was recorded")?;
                anyhow::ensure!(
                    !session.starts_with('-')
                        && session
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'),
                    "Native session ID is not safe to use as a command argument"
                );
                let (client, flag) = match row.provider.as_deref() {
                    Some("codex") => ("codex", "resume"),
                    Some("claude") | Some("claude-code") => ("claude", "--resume"),
                    Some("opencode") => ("opencode", "--session"),
                    _ => anyhow::bail!("No resume command is configured for this provider"),
                };
                let checkout =
                    tracker.select_checkout(&row.space_slug, &row.task_slug, repo.as_deref())?;
                if print {
                    if let Some(path) = checkout {
                        eprintln!("Working directory: {}", path.display());
                    }
                    println!("{client} {flag} {session}");
                    return Ok(());
                }
                let mut command = std::process::Command::new(bernard::clients::executable(client));
                if let Some(path) = checkout {
                    command
                        .current_dir(path)
                        .env("AGENTSPACES_WORKSPACE", tracker.root())
                        .env("AGENTSPACES_SPACE", &row.space_slug)
                        .env("AGENTSPACES_TASK", &row.task_slug);
                }
                crate::connection::configure(
                    &mut command,
                    client,
                    &tracker,
                    &row.space_slug,
                    &row.task_slug,
                )?;
                command.args([flag, &session]);
                launch(
                    &tracker,
                    &mut command,
                    &row.space_slug,
                    &row.task_slug,
                    Some(&row.agent_id),
                )
            }
            Some(Command::Agent {
                command: AgentCommand::Inspect { id, json: false },
            }) => terminal::print_agent(&tracker, &id),
            Some(Command::Agent {
                command: AgentCommand::Inspect { id, json: true },
            }) => {
                let agent = tracker
                    .inspect_agent(&id)
                    .and_then(|row| row.with_context(|| format!("Agent {id} was not found")))?;
                print_json(&agent)
            }
            Some(Command::Approval {
                command: ApprovalCommand::List { json },
            }) => {
                let approvals = tracker.list_approvals()?;
                if json {
                    return print_json(&approvals);
                }
                println!("Approval\tSpace\tTask\tStatus\tScope");
                for approval in approvals {
                    println!(
                        "{}\t{}\t{}\t{}\t{}",
                        approval.id,
                        approval.space_slug,
                        approval.task_slug,
                        approval.status,
                        approval.scope
                    );
                }
                Ok(())
            }
            Some(Command::Approval {
                command:
                    ApprovalCommand::Decide {
                        id,
                        decision,
                        reason,
                    },
            }) => {
                let decision = match decision {
                    DecisionArgument::Approve => ApprovalDecision::Approve,
                    DecisionArgument::Reject => ApprovalDecision::Reject,
                };
                print_json(&tracker.decide_approval(&id, decision, reason.as_deref())?)
            }
            Some(Command::Mcp) => mcp::run(&tracker),
            Some(Command::Task {
                command: TaskCommand::GraphHandoff { .. },
            }) => {
                unreachable!("graph handoff is handled before opening the workspace")
            }
            #[cfg(windows)]
            Some(Command::Install) => unreachable!("installation handled before opening workspace"),
            Some(Command::Init) => unreachable!("init is handled before opening the workspace"),
        }
    }
}

// The native client owns the terminal. Sync again after it has flushed the final turn.
fn launch(
    tracker: &Bernard,
    command: &mut std::process::Command,
    space: &str,
    task: &str,
    resume: Option<&str>,
) -> Result<()> {
    let receipt = crate::connection::Checkin::begin(command, tracker, resume)?;
    command
        .env("AGENTSPACES_WORKSPACE", tracker.root())
        .env("AGENTSPACES_SPACE", space)
        .env("AGENTSPACES_TASK", task)
        .env_remove("CODEX_THREAD_ID")
        .env_remove("AGENTSPACES_LAUNCH");
    let status =
        crate::connection::run(command, tracker).context("Could not launch the native client")?;
    anyhow::ensure!(status.success(), "Client exited with {status}");
    let row = receipt.verify(tracker, space, task, resume)?;
    let short = &row.agent_id[..8];
    match tracker.capture_sync(&row.agent_id, None) {
        Ok(c) => eprintln!(
            "Agent {short} · {} · capture {} ({} messages)",
            row.status, c.status, c.messages
        ),
        Err(e) => {
            eprintln!("Agent {short} capture incomplete: {e}. Check capture status {short}")
        }
    }
    if row.status != "completed" {
        eprintln!(
            "No verified completion for {short}. Review the work before using agent finish {short} --summary <text>"
        );
    }
    Ok(())
}

fn print_json(value: &impl Serialize) -> Result<()> {
    println!("{}", serde_json::to_string(value)?);
    Ok(())
}

fn default_workspace() -> Result<PathBuf> {
    #[cfg(target_os = "windows")]
    let path = env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("AgentSpaces"));

    #[cfg(target_os = "macos")]
    let path = env::var_os("HOME")
        .map(|base| PathBuf::from(base).join("Library/Application Support/AgentSpaces"));

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let path = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|base| base.is_absolute())
        .map(|base| base.join("agentspaces"))
        .or_else(|| {
            env::var_os("HOME").map(|base| PathBuf::from(base).join(".local/share/agentspaces"))
        });

    path.filter(|path| path.is_absolute())
        .context("Could not find the local data directory. Pass --workspace <path>.")
}
