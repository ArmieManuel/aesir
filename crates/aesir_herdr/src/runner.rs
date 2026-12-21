use std::io::{self, Read};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub const CALL_TIMEOUT: Duration = Duration::from_secs(10);

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
#[cfg(windows)]
const DETACHED_PROCESS: u32 = 0x0000_0008;
#[cfg(windows)]
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

/// How long to wait for the pipes to close after the child has exited.
const PIPE_GRACE: Duration = Duration::from_millis(300);
const POLL_INTERVAL: Duration = Duration::from_millis(10);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutput {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

pub trait Runner: Send + Sync {
    /// Runs to completion; a call exceeding `timeout` is killed and fails with
    /// [`io::ErrorKind::TimedOut`].
    fn run(
        &self,
        program: &Path,
        args: &[String],
        env: &[(String, String)],
        timeout: Duration,
    ) -> io::Result<CommandOutput>;

    /// Starts a long-lived process that outlives the caller, with `env` on top of the
    /// inherited environment.
    fn spawn_detached(
        &self,
        program: &Path,
        args: &[String],
        env: &[(String, String)],
    ) -> io::Result<()>;
}

pub struct SystemRunner;

fn command(program: &Path, args: &[String], env: &[(String, String)]) -> Command {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .envs(env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::null());
    cmd
}

/// Captured pipe output, readable at any time, plus a signal that the pipe hit EOF.
struct Captured {
    buf: Arc<Mutex<Vec<u8>>>,
    eof: Receiver<()>,
}

impl Captured {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.buf.lock().unwrap_or_else(|e| e.into_inner())).into_owned()
    }
}

fn drain<T: Read + Send + 'static>(pipe: Option<T>) -> Captured {
    let buf = Arc::new(Mutex::new(Vec::new()));
    let (tx, eof) = mpsc::channel();
    let shared = Arc::clone(&buf);
    thread::spawn(move || {
        if let Some(mut pipe) = pipe {
            let mut chunk = [0u8; 4096];
            while let Ok(n) = pipe.read(&mut chunk) {
                if n == 0 {
                    break;
                }
                shared
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .extend_from_slice(&chunk[..n]);
            }
        }
        let _ = tx.send(());
    });
    Captured { buf, eof }
}

impl Runner for SystemRunner {
    fn run(
        &self,
        program: &Path,
        args: &[String],
        env: &[(String, String)],
        timeout: Duration,
    ) -> io::Result<CommandOutput> {
        let mut cmd = command(program, args, env);
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = cmd.spawn()?;
        let stdout = drain(child.stdout.take());
        let stderr = drain(child.stderr.take());
        let deadline = Instant::now() + timeout;
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            if Instant::now() >= deadline {
                // The drain threads are left to finish on their own: a grandchild may keep
                // the pipes open and joining them could hang past the timeout.
                let _ = child.kill();
                let _ = child.wait();
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "herdr call timed out",
                ));
            }
            thread::sleep(POLL_INTERVAL);
        };
        // A grandchild that inherited the pipes can keep them open after the child exits;
        // wait only a short grace period and return what was captured so far.
        let grace_end =
            Instant::now() + PIPE_GRACE.min(deadline.saturating_duration_since(Instant::now()));
        for captured in [&stdout, &stderr] {
            let left = grace_end.saturating_duration_since(Instant::now());
            let _ = captured.eof.recv_timeout(left);
        }
        Ok(CommandOutput {
            success: status.success(),
            stdout: stdout.text(),
            stderr: stderr.text(),
        })
    }

    fn spawn_detached(
        &self,
        program: &Path,
        args: &[String],
        env: &[(String, String)],
    ) -> io::Result<()> {
        let mut cmd = command(program, args, env);
        cmd.stdout(Stdio::null()).stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
        }
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            // SAFETY: setsid is async-signal-safe and runs between fork and exec.
            unsafe {
                cmd.pre_exec(|| {
                    if libc::setsid() == -1 {
                        return Err(io::Error::last_os_error());
                    }
                    Ok(())
                });
            }
        }
        // The child is intentionally not waited on; it outlives this process.
        cmd.spawn().map(drop)
    }
}

#[cfg(test)]
#[path = "runner_tests.rs"]
mod tests;
