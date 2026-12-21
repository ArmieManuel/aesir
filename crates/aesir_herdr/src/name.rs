use std::path::Path;

const MAX_LEN: usize = 32;

/// Builds a valid Herdr agent name (`[a-z][a-z0-9_-]{0,31}`) from a folder name,
/// adding a numeric suffix when it collides with `existing`.
pub fn agent_name_for(folder: &Path, existing: &[String]) -> String {
    let raw = folder
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    let mut cleaned = String::new();
    for c in raw.chars() {
        let c = if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-' {
            c
        } else {
            '-'
        };
        if c == '-' && cleaned.ends_with('-') {
            continue;
        }
        cleaned.push(c);
    }
    let mut base = cleaned.trim_matches('-').to_string();
    if base.is_empty() {
        base = "agent".to_string();
    } else if !base.starts_with(|c: char| c.is_ascii_lowercase()) {
        base = format!("a-{base}");
    }
    let base = truncate(&base, MAX_LEN);

    if !existing.contains(&base) {
        return base;
    }
    (2u32..)
        .map(|n| {
            let suffix = format!("-{n}");
            format!("{}{suffix}", truncate(&base, MAX_LEN - suffix.len()))
        })
        .find(|candidate| !existing.contains(candidate))
        .expect("an unused suffix exists")
}

fn truncate(s: &str, max: usize) -> String {
    s.chars()
        .take(max)
        .collect::<String>()
        .trim_end_matches('-')
        .to_string()
}

#[cfg(test)]
#[path = "name_tests.rs"]
mod tests;
