use super::*;

const CREATE: &str = include_str!("../tests/fixtures/workspace_create.docs.json");
const RUN_JSON: &str = include_str!("../tests/fixtures/status_server_running.json");
const STOP_JSON: &str = include_str!("../tests/fixtures/status_server_stopped.json");
const RUN_TXT: &str = include_str!("../tests/fixtures/status_server_running.txt");
const STOP_TXT: &str = include_str!("../tests/fixtures/status_server_stopped.txt");
const VERSION: &str = include_str!("../tests/fixtures/version.txt");

#[test]
fn parse_workspace_create_fixture() {
    assert_eq!(parse_workspace_create(CREATE).unwrap(), "w1:p1");
}

#[test]
fn parse_workspace_create_ignores_noise() {
    let noisy = format!("warning: x\n{CREATE}\n");
    assert_eq!(parse_workspace_create(&noisy).unwrap(), "w1:p1");
}

#[test]
fn parse_workspace_create_rejects_garbage() {
    assert!(matches!(
        parse_workspace_create("oops"),
        Err(HerdrError::UnexpectedOutput(_))
    ));
}

#[test]
fn server_running_rule() {
    assert!(parse_server_running(true, RUN_JSON));
    assert!(!parse_server_running(true, STOP_JSON));
    assert!(parse_server_running(true, RUN_TXT));
    assert!(!parse_server_running(true, STOP_TXT));
    assert!(!parse_server_running(false, RUN_JSON));
}

#[test]
fn parse_version_fixture() {
    assert_eq!(parse_version(VERSION).as_deref(), Some("0.9.5"));
    assert_eq!(parse_version("nonsense"), None);
}
