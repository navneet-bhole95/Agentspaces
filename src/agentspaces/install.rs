//! Per-user Windows installation. Keep arguments separate from the fixed script.
use anyhow::{Context, Result, ensure};
use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

pub fn run(workspace: Option<&Path>) -> Result<()> {
    let windows = PathBuf::from(env::var_os("SystemRoot").context("Missing Windows directory")?);
    let mut process = Command::new(windows.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
    process
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("install.ps1"),
        ])
        .env("AGENTSPACES_INSTALL_SOURCE", env::current_exe()?)
        .env_remove("PSModulePath")
        .env_remove("AGENTSPACES_INSTALL_ROOT");
    if let Some(path) = workspace {
        process.env("AGENTSPACES_INSTALL_ROOT", path);
    }
    ensure!(
        process
            .status()
            .context("Start Windows PowerShell for installation")?
            .success(),
        "Installation failed. Check the error above."
    );
    Ok(())
}
