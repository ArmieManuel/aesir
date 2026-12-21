use std::path::Path;
use std::time::{Duration, Instant};

use super::*;

#[cfg(windows)]
fn echo() -> (&'static str, Vec<String>) {
    ("cmd", vec!["/C".into(), "echo hi".into()])
}

#[cfg(unix)]
fn echo() -> (&'static str, Vec<String>) {
    ("sh", vec!["-c".into(), "echo hi".into()])
}

#[cfg(windows)]
fn sleep3() -> (&'static str, Vec<String>) {
    (
        "powershell",
        vec![
            "-NoProfile".into(),
            "-Command".into(),
            "Start-Sleep 3".into(),
        ],
    )
}

#[cfg(unix)]
fn sleep3() -> (&'static str, Vec<String>) {
    ("sh", vec!["-c".into(), "sleep 3".into()])
}

#[test]
fn system_runner_runs_and_times_out() {
    let (prog, args) = echo();
    let out = SystemRunner
        .run(Path::new(prog), &args, &[], Duration::from_secs(10))
        .unwrap();
    assert!(out.success);
    assert_eq!(out.stdout.trim(), "hi");

    let (prog, args) = sleep3();
    let started = Instant::now();
    let err = SystemRunner
        .run(Path::new(prog), &args, &[], Duration::from_secs(1))
        .unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::TimedOut);
    assert!(started.elapsed() < Duration::from_millis(2500));
}

#[test]
fn system_runner_applies_env() {
    #[cfg(windows)]
    let (prog, args) = ("cmd", vec!["/C".to_string(), "echo %AESIR_T%".to_string()]);
    #[cfg(unix)]
    let (prog, args) = ("sh", vec!["-c".to_string(), "echo $AESIR_T".to_string()]);
    let env = [("AESIR_T".to_string(), "zed".to_string())];
    let out = SystemRunner
        .run(Path::new(prog), &args, &env, Duration::from_secs(10))
        .unwrap();
    assert_eq!(out.stdout.trim(), "zed");
}

#[cfg(windows)]
fn leaky() -> (&'static str, Vec<String>) {
    (
        "powershell",
        vec![
            "-NoProfile".into(),
            "-Command".into(),
            "Start-Process powershell -ArgumentList '-NoProfile','-Command','Start-Sleep 5' -NoNewWindow; echo hi".into(),
        ],
    )
}

#[cfg(unix)]
fn leaky() -> (&'static str, Vec<String>) {
    ("sh", vec!["-c".into(), "sleep 5 & echo hi".into()])
}

#[test]
fn background_process_holding_pipe_does_not_hang_run() {
    let (prog, args) = leaky();
    let started = Instant::now();
    let out = SystemRunner
        .run(Path::new(prog), &args, &[], Duration::from_secs(3))
        .unwrap();
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "{:?}",
        started.elapsed()
    );
    assert!(out.stdout.contains("hi"), "{out:?}");
}
