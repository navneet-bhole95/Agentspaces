pub mod capture;
pub mod clients;
pub mod documents;
pub mod graph;
mod model;
pub mod order;
mod store;
mod workflow;
mod workspace;

use std::path::{Path, PathBuf};

use anyhow::Result;
pub use model::{
    ActivityReport, AgentRow, Approval, ApprovalDecision, BernardError, CheckApproval,
    RegisterAgent, Registration, ReportActivity, Repository, RequestApproval, Space, Task,
};

pub use store::browser::{Browser, Group, Page};

pub struct Bernard {
    root: PathBuf,
}

impl Bernard {
    pub fn init(root: &Path) -> Result<Self> {
        let root = workspace::canonicalize_for_init(root)?;
        store::initialize(&root)?;
        workspace::initialize(&root)?;
        Ok(Self { root })
    }

    pub fn open(root: &Path) -> Result<Self> {
        let root = root.canonicalize()?;
        store::connect(&root)?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn overview(&self) -> Result<Vec<AgentRow>> {
        store::overview::overview(&store::connect(&self.root)?)
    }

    pub fn inspect_agent(&self, id: &str) -> Result<Option<AgentRow>> {
        store::overview::inspect_agent(&store::connect(&self.root)?, id)
    }
}
pub mod index;
