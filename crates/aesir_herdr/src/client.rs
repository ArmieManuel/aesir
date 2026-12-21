use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use crate::runner::{CommandOutput, Runner, CALL_TIMEOUT};
use crate::{
    args, parse_server_running, parse_version, parse_workspace_create, HerdrError, SESSION,
};

pub const MISSING_NOTICE: &str = "Aesir's agent host is missing; reinstall Aesir.";

/// Herdr's own network features (update and agent-detection manifest checks) stay off.
pub const OFFLINE_CONFIG: &str = "[update]\nversion_check = false\nmanifest_check = false\n";

const CONFIG_ENV: &str = "HERDR_CONFIG_PATH";
const SERVER_POLL_INTERVAL: Duration = Duration::from_millis(250);
const SERVER_WAIT: Duration = Duration::from_secs(5);
/// A status query is local and fast; a stuck one must not eat the whole wait budget.
const STATUS_TIMEOUT: Duration = Duration::from_secs(1);

/// Aesir owns this file, so it is overwritten on every call.
pub fn write_offline_config(path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, OFFLINE_CONFIG)
}

pub struct Herdr<R: Runner> {
    bin: PathBuf,
    config_path: PathBuf,
    runner: R,
}

fn io_failure(err: &io::Error) -> HerdrError {
    match err.kind() {
        io::ErrorKind::NotFound => HerdrError::NotInstalled,
        _ => HerdrError::CommandFailed {
            stderr: err.to_string(),
        },
    }
}

impl<R: Runner> Herdr<R> {
    pub fn new(bin: PathBuf, config_path: PathBuf, runner: R) -> Self {
        Self {
            bin,
            config_path,
            runner,
        }
    }

    fn config_env(&self) -> (String, String) {
        (
            CONFIG_ENV.to_string(),
            self.config_path.to_string_lossy().into_owned(),
        )
    }

    fn exec(&self, args: &[String]) -> Result<CommandOutput, HerdrError> {
        let out = self
            .runner
            .run(&self.bin, args, &[self.config_env()], CALL_TIMEOUT)
            .map_err(|e| io_failure(&e))?;
        if out.success {
            Ok(out)
        } else {
            Err(HerdrError::CommandFailed { stderr: out.stderr })
        }
    }

    pub fn version(&self) -> Result<String, HerdrError> {
        let out = self.exec(&args::version())?;
        parse_version(&out.stdout)
            .ok_or_else(|| HerdrError::UnexpectedOutput(out.stdout.trim().to_string()))
    }

    pub fn server_running(&self) -> bool {
        self.server_running_within(STATUS_TIMEOUT)
    }

    fn server_running_within(&self, timeout: Duration) -> bool {
        self.runner
            .run(
                &self.bin,
                &args::server_status(),
                &[self.config_env()],
                timeout,
            )
            .map(|out| parse_server_running(out.success, &out.stdout))
            .unwrap_or(false)
    }

    /// Starts the server if it is not running and waits up to 5 s for it to answer.
    pub fn ensure_server(&self, env: &[(String, String)]) -> Result<(), HerdrError> {
        if self.server_running() {
            return Ok(());
        }
        write_offline_config(&self.config_path).map_err(|e| HerdrError::CommandFailed {
            stderr: e.to_string(),
        })?;
        let mut spawn_env = vec![self.config_env()];
        spawn_env.extend_from_slice(env);
        self.runner
            .spawn_detached(&self.bin, &args::server_start(), &spawn_env)
            .map_err(|e| io_failure(&e))?;
        let end = Instant::now() + SERVER_WAIT;
        while Instant::now() < end {
            thread::sleep(SERVER_POLL_INTERVAL.min(end.saturating_duration_since(Instant::now())));
            let budget = end.saturating_duration_since(Instant::now());
            if self
                .server_running_within(STATUS_TIMEOUT.min(budget.max(Duration::from_millis(100))))
            {
                return Ok(());
            }
        }
        Err(HerdrError::ServerUnavailable)
    }

    /// Creates a workspace for `cwd` and returns its root pane id.
    pub fn create_workspace(&self, cwd: &Path) -> Result<String, HerdrError> {
        let label = cwd
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| cwd.to_string_lossy().into_owned());
        let out = self.exec(&args::workspace_create(cwd, &label))?;
        parse_workspace_create(&out.stdout)
    }

    pub fn start_agent(&self, name: &str, pane_id: &str) -> Result<(), HerdrError> {
        self.exec(&args::agent_start(name, pane_id)).map(drop)
    }
}

fn ps_quote(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', "''"))
}

fn sh_quote(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', r"'\''"))
}

pub fn powershell_agents_command(bin: &Path, config_path: &Path) -> String {
    format!(
        "$env:{CONFIG_ENV}={}; & {} --session {SESSION}",
        ps_quote(config_path),
        ps_quote(bin)
    )
}

pub fn posix_agents_command(bin: &Path, config_path: &Path) -> String {
    format!(
        "{CONFIG_ENV}={} {} --session {SESSION}",
        sh_quote(config_path),
        sh_quote(bin)
    )
}

/// The shell command the Agents tab runs. On Windows the caller forces the pane's shell to
/// PowerShell.
pub fn agents_tab_command(bin: &Path, config_path: &Path) -> String {
    if cfg!(windows) {
        powershell_agents_command(bin, config_path)
    } else {
        posix_agents_command(bin, config_path)
    }
}

#[cfg(test)]
#[path = "client_tests.rs"]
mod tests;
