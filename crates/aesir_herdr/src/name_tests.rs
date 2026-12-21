use super::*;

fn valid(name: &str) -> bool {
    let mut chars = name.chars();
    name.len() <= 32
        && chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

#[test]
fn name_from_plain_folder() {
    assert_eq!(agent_name_for(Path::new("/x/My Repo"), &[]), "my-repo");
}

#[test]
fn name_from_non_ascii_folder() {
    let n = agent_name_for(Path::new("/x/Ñandú api"), &[]);
    assert!(valid(&n));
    assert_eq!(n, "and-api");
}

#[test]
fn name_with_leading_digit() {
    assert_eq!(agent_name_for(Path::new("/x/2048"), &[]), "a-2048");
}

#[test]
fn name_empty_after_cleaning() {
    assert_eq!(agent_name_for(Path::new("/x/ñ"), &[]), "agent");
}

#[test]
fn name_truncated_to_32() {
    let folder = format!("/x/{}", "abcdefghij".repeat(5));
    let n = agent_name_for(Path::new(&folder), &[]);
    assert!(n.len() <= 32);
    assert!(valid(&n));
}

#[test]
fn name_collision_suffix() {
    let existing = vec!["api".to_string(), "api-2".to_string()];
    assert_eq!(agent_name_for(Path::new("/x/api"), &existing), "api-3");

    let base = "a".repeat(32);
    let n = agent_name_for(Path::new(&format!("/x/{base}")), &[base.clone()]);
    assert!(n.len() <= 32);
    assert!(n.ends_with("-2"));
    assert!(valid(&n));
}
