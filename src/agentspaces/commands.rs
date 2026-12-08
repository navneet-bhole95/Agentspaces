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
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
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
    Create {
        space: String,
        slug: String,
        #[arg(long)]
        title: Option<String>,
        /// Create a repo-free planning Task.
        #[arg(long)]
        discovery: bool,
    },
}

#[derive(Subcommand)]
enum AgentCommand {
    Inspect {
        id: String,
        #[arg(long)]
        json: bool,
    },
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
        let root = match self.workspace {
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
            Some(Command::Init) => unreachable!("init is handled before opening the workspace"),
        }
    }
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
