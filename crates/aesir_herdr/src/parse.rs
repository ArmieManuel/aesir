use serde_json::Value;

use crate::HerdrError;

/// Herdr may print warnings around its JSON, so the last line that parses wins.
fn last_json_line(stdout: &str) -> Option<Value> {
    stdout.lines().rev().find_map(|line| {
        serde_json::from_str::<Value>(line.trim())
            .ok()
            .filter(Value::is_object)
    })
}

/// Returns the root pane id of the newly created workspace.
pub fn parse_workspace_create(stdout: &str) -> Result<String, HerdrError> {
    last_json_line(stdout)
        .as_ref()
        .and_then(|v| v.pointer("/result/root_pane/pane_id"))
        .and_then(Value::as_str)
        .map(String::from)
        .ok_or_else(|| HerdrError::UnexpectedOutput(stdout.trim().to_string()))
}

/// Reads the JSON `running` flag, falling back to the text form (`status: running`).
pub fn parse_server_running(success: bool, stdout: &str) -> bool {
    if !success {
        return false;
    }
    if let Some(running) = last_json_line(stdout)
        .as_ref()
        .and_then(|v| v.get("running"))
        .and_then(Value::as_bool)
    {
        return running;
    }
    stdout.lines().any(|line| line.trim() == "status: running")
}

/// Extracts e.g. `0.9.5` from `herdr 0.9.5`.
pub fn parse_version(stdout: &str) -> Option<String> {
    stdout.lines().find_map(|line| {
        let mut words = line.split_whitespace();
        (words.next()? == "herdr").then(|| words.next().map(String::from))?
    })
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
