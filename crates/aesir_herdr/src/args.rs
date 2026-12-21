use std::path::Path;

use crate::SESSION;

fn with_session(rest: &[&str]) -> Vec<String> {
    ["--session", SESSION]
        .into_iter()
        .chain(rest.iter().copied())
        .map(String::from)
        .collect()
}

pub fn version() -> Vec<String> {
    with_session(&["--version"])
}

pub fn server_status() -> Vec<String> {
    with_session(&["status", "server", "--json"])
}

pub fn server_start() -> Vec<String> {
    with_session(&["server"])
}

/// The folder is passed as a single argv element; it is never shell-joined. `--flag=value`
/// keeps a value starting with `-` from being read as a flag.
pub fn workspace_create(cwd: &Path, label: &str) -> Vec<String> {
    let mut args = with_session(&["workspace", "create"]);
    args.push(format!("--cwd={}", cwd.to_string_lossy()));
    args.push(format!("--label={label}"));
    args.push("--no-focus".to_string());
    args
}

pub fn agent_start(name: &str, pane_id: &str) -> Vec<String> {
    with_session(&[
        "agent", "start", name, "--kind", "claude", "--pane", pane_id,
    ])
}

#[cfg(test)]
#[path = "args_tests.rs"]
mod tests;
