use std::collections::{HashMap, VecDeque};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::*;
use crate::runner::{CommandOutput, Runner};

const RUN_JSON: &str = include_str!("../tests/fixtures/status_server_running.json");
const STOP_JSON: &str = include_str!("../tests/fixtures/status_server_stopped.json");
const CREATE: &str = include_str!("../tests/fixtures/workspace_create.docs.json");

#[derive(Clone)]
enum Resp {
    Out {
        success: bool,
        stdout: String,
        stderr: String,
    },
    TimedOut,
    /// Blocks for the given time, but never longer than the call's timeout.
    Stall(Duration),
}

fn ok(stdout: &str) -> Resp {
    Resp::Out {
        success: true,
        stdout: stdout.to_string(),
        stderr: String::new(),
    }
}

#[derive(Debug, Clone)]
struct Call {
    args: Vec<String>,
    env: Vec<(String, String)>,
    spawn: bool,
    config_contents_at_call: Option<String>,
}

#[derive(Default)]
struct State {
    calls: Mutex<Vec<Call>>,
    scripts: Mutex<HashMap<String, VecDeque<Resp>>>,
}

#[derive(Clone, Default)]
struct FakeRunner(Arc<State>);

impl FakeRunner {
    fn script(&self, key: &str, resps: Vec<Resp>) {
        self.0
            .scripts
            .lock()
            .unwrap()
            .insert(key.to_string(), resps.into());
    }
    fn calls(&self) -> Vec<Call> {
        self.0.calls.lock().unwrap().clone()
    }
    fn spawns(&self) -> Vec<Call> {
        self.calls().into_iter().filter(|c| c.spawn).collect()
    }
    fn record(&self, args: &[String], env: &[(String, String)], spawn: bool) {
        let config_contents_at_call = env
            .iter()
            .find(|(k, _)| k == "HERDR_CONFIG_PATH")
            .and_then(|(_, v)| std::fs::read_to_string(v).ok());
        self.0.calls.lock().unwrap().push(Call {
            args: args.to_vec(),
            env: env.to_vec(),
            spawn,
            config_contents_at_call,
        });
    }
}

impl Runner for FakeRunner {
    fn run(
        &self,
        _program: &Path,
        args: &[String],
        env: &[(String, String)],
        timeout: Duration,
    ) -> io::Result<CommandOutput> {
        self.record(args, env, false);
        let key = args[2..]
            .iter()
            .take(2)
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        let mut scripts = self.0.scripts.lock().unwrap();
        let queue = scripts
            .get_mut(&key)
            .unwrap_or_else(|| panic!("no script for {key:?}"));
        let resp = if queue.len() > 1 {
            queue.pop_front().unwrap()
        } else {
            queue[0].clone()
        };
        match resp {
            Resp::Stall(d) => {
                std::thread::sleep(d.min(timeout));
                Err(io::Error::new(io::ErrorKind::TimedOut, "timed out"))
            }
            Resp::TimedOut => Err(io::Error::new(io::ErrorKind::TimedOut, "timed out")),
            Resp::Out {
                success,
                stdout,
                stderr,
            } => Ok(CommandOutput {
                success,
                stdout,
                stderr,
            }),
        }
    }

    fn spawn_detached(
        &self,
        _program: &Path,
        args: &[String],
        env: &[(String, String)],
    ) -> io::Result<()> {
        self.record(args, env, true);
        Ok(())
    }
}

fn herdr(fake: &FakeRunner) -> (Herdr<FakeRunner>, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let cfg = dir.path().join("sub").join("herdr.toml");
    (
        Herdr::new(PathBuf::from("herdr-bin"), cfg, fake.clone()),
        dir,
    )
}

#[test]
fn ensure_server_does_not_spawn_when_running() {
    let fake = FakeRunner::default();
    fake.script("status server", vec![ok(RUN_JSON)]);
    let (h, _d) = herdr(&fake);
    h.ensure_server(&[]).unwrap();
    assert_eq!(fake.spawns().len(), 0);
}

#[test]
fn ensure_server_waits_until_running() {
    let fake = FakeRunner::default();
    fake.script(
        "status server",
        vec![ok(STOP_JSON), ok(STOP_JSON), ok(RUN_JSON)],
    );
    let (h, _d) = herdr(&fake);
    assert_eq!(h.ensure_server(&[]), Ok(()));
    assert_eq!(fake.spawns().len(), 1);
    assert_eq!(fake.spawns()[0].args, ["--session", "aesir", "server"]);
}

#[test]
fn ensure_server_gives_up() {
    let fake = FakeRunner::default();
    fake.script("status server", vec![ok(STOP_JSON)]);
    let (h, _d) = herdr(&fake);
    let started = Instant::now();
    assert_eq!(h.ensure_server(&[]), Err(HerdrError::ServerUnavailable));
    assert!(started.elapsed() < Duration::from_secs(6));
    assert_eq!(fake.spawns().len(), 1);
}

#[test]
fn ensure_server_is_bounded_when_status_calls_stall() {
    let fake = FakeRunner::default();
    fake.script("status server", vec![Resp::Stall(Duration::from_secs(60))]);
    let (h, _d) = herdr(&fake);
    let started = Instant::now();
    assert_eq!(h.ensure_server(&[]), Err(HerdrError::ServerUnavailable));
    assert!(
        started.elapsed() < Duration::from_secs(7),
        "{:?}",
        started.elapsed()
    );
}

#[test]
fn timeout_becomes_command_failed() {
    let fake = FakeRunner::default();
    fake.script("--version", vec![Resp::TimedOut]);
    let (h, _d) = herdr(&fake);
    assert!(matches!(h.version(), Err(HerdrError::CommandFailed { .. })));
}

#[test]
fn nonzero_exit_carries_stderr() {
    let fake = FakeRunner::default();
    fake.script(
        "workspace create",
        vec![Resp::Out {
            success: false,
            stdout: String::new(),
            stderr: "bad cwd".into(),
        }],
    );
    let (h, _d) = herdr(&fake);
    match h.create_workspace(Path::new("/nope")) {
        Err(HerdrError::CommandFailed { stderr }) => assert!(stderr.contains("bad cwd")),
        other => panic!("{other:?}"),
    }
}

#[test]
fn create_workspace_returns_pane_and_labels_with_folder_name() {
    let fake = FakeRunner::default();
    fake.script("workspace create", vec![ok(CREATE)]);
    let (h, _d) = herdr(&fake);
    assert_eq!(h.create_workspace(Path::new("/work/api")).unwrap(), "w1:p1");
    let args = &fake.calls()[0].args;
    assert!(args.contains(&"--label=api".to_string()), "{args:?}");
}

#[test]
fn version_parses() {
    let fake = FakeRunner::default();
    fake.script("--version", vec![ok("herdr 0.9.5\n")]);
    let (h, _d) = herdr(&fake);
    assert_eq!(h.version().unwrap(), "0.9.5");
}

#[test]
fn offline_config_contents() {
    assert_eq!(
        OFFLINE_CONFIG,
        "[update]\nversion_check = false\nmanifest_check = false\n"
    );
}

#[test]
fn write_offline_config_creates_dirs() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a").join("b").join("herdr.toml");
    write_offline_config(&path).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), OFFLINE_CONFIG);
    std::fs::write(&path, "junk").unwrap();
    write_offline_config(&path).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), OFFLINE_CONFIG);
}

#[test]
fn every_call_sets_config_env() {
    let fake = FakeRunner::default();
    fake.script("status server", vec![ok(STOP_JSON), ok(RUN_JSON)]);
    fake.script("--version", vec![ok("herdr 0.9.5\n")]);
    let (h, d) = herdr(&fake);
    let cfg = d.path().join("sub").join("herdr.toml");
    h.version().unwrap();
    h.ensure_server(&[("X".to_string(), "1".to_string())])
        .unwrap();
    let want = (
        "HERDR_CONFIG_PATH".to_string(),
        cfg.to_string_lossy().into_owned(),
    );
    let calls = fake.calls();
    assert!(calls.len() >= 3);
    for c in &calls {
        assert!(c.env.contains(&want), "{c:?}");
    }
    let spawn = &fake.spawns()[0];
    assert!(spawn.env.contains(&("X".to_string(), "1".to_string())));
}

#[test]
fn ensure_server_writes_offline_config_before_spawn() {
    let fake = FakeRunner::default();
    fake.script("status server", vec![ok(STOP_JSON), ok(RUN_JSON)]);
    let (h, _d) = herdr(&fake);
    h.ensure_server(&[]).unwrap();
    assert_eq!(
        fake.spawns()[0].config_contents_at_call.as_deref(),
        Some(OFFLINE_CONFIG)
    );
}

#[test]
fn ensure_server_reports_config_write_failure() {
    let dir = tempfile::tempdir().unwrap();
    let blocker = dir.path().join("file");
    std::fs::write(&blocker, "x").unwrap();
    let fake = FakeRunner::default();
    fake.script("status server", vec![ok(STOP_JSON)]);
    let h = Herdr::new(PathBuf::from("b"), blocker.join("herdr.toml"), fake.clone());
    assert!(matches!(
        h.ensure_server(&[]),
        Err(HerdrError::CommandFailed { .. })
    ));
    assert_eq!(fake.spawns().len(), 0);
}

#[test]
fn agents_tab_command_quotes_path() {
    let cfg = Path::new(r"C:\Users\me\AppData\Roaming\Aesir\herdr.toml");
    assert_eq!(
        powershell_agents_command(Path::new(r"C:\Program Files\Aesir\herdr.exe"), cfg),
        r"$env:HERDR_CONFIG_PATH='C:\Users\me\AppData\Roaming\Aesir\herdr.toml'; & 'C:\Program Files\Aesir\herdr.exe' --session aesir"
    );
    assert_eq!(
        powershell_agents_command(
            Path::new(r"C:\O'Neil\herdr.exe"),
            Path::new(r"C:\O'Neil\c.toml")
        ),
        r"$env:HERDR_CONFIG_PATH='C:\O''Neil\c.toml'; & 'C:\O''Neil\herdr.exe' --session aesir"
    );
    assert_eq!(
        posix_agents_command(
            Path::new("/opt/My Apps/herdr"),
            Path::new("/home/me/aesir/herdr.toml")
        ),
        "HERDR_CONFIG_PATH='/home/me/aesir/herdr.toml' '/opt/My Apps/herdr' --session aesir"
    );
    assert_eq!(
        posix_agents_command(Path::new("/opt/it's/herdr"), Path::new("/c/it's.toml")),
        r"HERDR_CONFIG_PATH='/c/it'\''s.toml' '/opt/it'\''s/herdr' --session aesir"
    );
    let picked = agents_tab_command(Path::new("/b"), Path::new("/c"));
    if cfg!(windows) {
        assert!(picked.starts_with("$env:"));
    } else {
        assert!(picked.starts_with("HERDR_CONFIG_PATH="));
    }
}

#[test]
fn missing_notice_text() {
    assert_eq!(
        MISSING_NOTICE,
        "Aesir's agent host is missing; reinstall Aesir."
    );
}
