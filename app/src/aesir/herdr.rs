//! Glue between the app and the bundled Herdr agent host (`aesir_herdr`).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use aesir_herdr::{
    agents_tab_command, locate_bundled_herdr, write_offline_config, Herdr, HerdrError,
    SystemRunner, MISSING_NOTICE,
};
use futures::future::{BoxFuture, FutureExt as _};
use warpui::r#async::FutureExt as _;
use warpui::{AppContext, Entity, ModelContext, SingletonEntity};

use crate::launch_configs::launch_config::{CommandTemplate, PaneMode, PaneTemplateType};
use crate::pane_group::PanesLayout;
use crate::view_components::DismissibleToast;
use crate::workspace::{ToastStack, Workspace};

#[cfg(feature = "local_tty")]
use crate::terminal::local_shell::LocalShellState;

const AGENTS_TAB_TITLE: &str = "Agents";
const HERDR_BIN_OVERRIDE_ENV: &str = "AESIR_HERDR_BIN";
const PATH_CAPTURE_TIMEOUT: Duration = Duration::from_secs(8);

static MISSING_NOTICE_SHOWN: AtomicBool = AtomicBool::new(false);

/// Owns the startup task so its callback can reach the app on the UI thread.
struct HerdrStartup;

impl Entity for HerdrStartup {
    type Event = ();
}

impl SingletonEntity for HerdrStartup {}

enum StartupOutcome {
    Missing,
    Failed(String),
    Ready,
}

/// Starts the bundled Herdr server without blocking the UI thread.
pub fn on_launch(ctx: &mut AppContext) {
    ctx.add_singleton_model(|ctx| {
        let path_future = login_shell_path(ctx);
        ctx.spawn(
            async move {
                let path = path_future
                    .with_timeout(PATH_CAPTURE_TIMEOUT)
                    .await
                    .ok()
                    .flatten();
                let (tx, rx) = async_channel::bounded(1);
                std::thread::spawn(move || {
                    let _ = tx.send_blocking(start_server(path));
                });
                rx.recv()
                    .await
                    .unwrap_or_else(|_| StartupOutcome::Failed("startup worker stopped".into()))
            },
            |_, outcome, ctx| match outcome {
                StartupOutcome::Missing => show_missing_notice_once(ctx),
                StartupOutcome::Failed(message) => {
                    show_error_toast(&format!("Herdr: {message}"), ctx)
                }
                // AESIR: TODO(Task 3b): open Agents tab when list_agents is non-empty
                StartupOutcome::Ready => {}
            },
        );
        HerdrStartup
    });
}

/// Focuses the "Agents" tab in the active window, creating it if needed.
#[allow(dead_code)] // AESIR: used by Task 5
pub fn open_or_focus_agents_tab(ctx: &mut AppContext) {
    let Some(bin) = bundled_herdr() else {
        show_missing_notice_once(ctx);
        return;
    };
    let config_path = herdr_config_path();
    if !config_path.exists() {
        if let Err(err) = write_offline_config(&config_path) {
            log::warn!(
                "Could not write Herdr config {}: {err}",
                config_path.display()
            );
        }
    }
    let command = agents_tab_command(&bin, &config_path);

    let window_id = ctx
        .windows()
        .active_window()
        .or_else(|| ctx.windows().ordered_window_ids().first().copied());
    let Some(window_id) = window_id else {
        return;
    };
    let Some(workspace) = ctx
        .views_of_type::<Workspace>(window_id)
        .and_then(|views| views.first().cloned())
    else {
        return;
    };

    workspace.update(ctx, |workspace, ctx| {
        let existing = (0..workspace.tab_count()).find(|&index| {
            let pane_group = workspace.get_pane_group_view_unchecked(index).as_ref(ctx);
            pane_group.custom_title(ctx).as_deref() == Some(AGENTS_TAB_TITLE)
        });
        if let Some(index) = existing {
            workspace.activate_tab(index, ctx);
            return;
        }
        let layout = PanesLayout::Template(PaneTemplateType::PaneTemplate {
            cwd: dirs::home_dir().unwrap_or_default(),
            commands: vec![CommandTemplate { exec: command }],
            is_focused: Some(true),
            pane_mode: PaneMode::default(),
            // The tab command uses PowerShell syntax on Windows and POSIX sh elsewhere.
            shell: cfg!(windows).then(|| "powershell".to_string()),
        });
        workspace.add_tab_with_pane_layout(
            layout,
            Arc::new(HashMap::new()),
            Some(AGENTS_TAB_TITLE.into()),
            ctx,
        );
    });
}

/// Shows [`MISSING_NOTICE`] at most once per launch.
pub fn show_missing_notice_once(ctx: &mut AppContext) {
    if MISSING_NOTICE_SHOWN.swap(true, Ordering::SeqCst) {
        return;
    }
    show_error_toast(MISSING_NOTICE, ctx);
}

fn show_error_toast(message: &str, ctx: &mut AppContext) {
    let window_id = ctx
        .windows()
        .active_window()
        .or_else(|| ctx.windows().ordered_window_ids().first().copied());
    let Some(window_id) = window_id else {
        return;
    };
    ToastStack::handle(ctx).update(ctx, |stack, ctx| {
        stack.add_persistent_toast(DismissibleToast::error(message.to_string()), window_id, ctx);
    });
}

/// Runs on a worker thread: every Herdr call blocks.
fn start_server(path: Option<String>) -> StartupOutcome {
    let Some(bin) = bundled_herdr() else {
        return StartupOutcome::Missing;
    };
    let herdr = Herdr::new(bin, herdr_config_path(), SystemRunner);
    // HOME/USERPROFILE are inherited from Aesir's own environment.
    let env: Vec<(String, String)> = path.map(|p| ("PATH".to_string(), p)).into_iter().collect();
    match herdr.ensure_server(&env) {
        Ok(()) => StartupOutcome::Ready,
        Err(HerdrError::NotInstalled) => StartupOutcome::Missing,
        Err(err) => StartupOutcome::Failed(err.to_string()),
    }
}

fn bundled_herdr() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    // On the AppImage `usr/bin` holds symlinks; the real files sit in `opt/warpdotdev/aesir`.
    // Windows keeps the plain path: `canonicalize` there yields `\\?\` paths that PowerShell
    // commands and Herdr would then have to understand.
    #[cfg(not(windows))]
    let exe = exe.canonicalize().unwrap_or(exe);
    let exe_dir = exe.parent()?;
    locate_bundled_herdr(exe_dir, std::env::var_os(HERDR_BIN_OVERRIDE_ENV).as_deref())
}

/// Aesir owns this file; it is separate from Herdr's own `%APPDATA%\herdr` config.
fn herdr_config_path() -> PathBuf {
    warp_core::paths::state_dir()
        .join("herdr")
        .join("config.toml")
}

fn login_shell_path(ctx: &ModelContext<HerdrStartup>) -> BoxFuture<'static, Option<String>> {
    #[cfg(feature = "local_tty")]
    if ctx.has_singleton_model::<LocalShellState>() {
        return LocalShellState::as_ref(ctx).read_interactive_path_env_var_now();
    }
    let _ = ctx;
    futures::future::ready(None).boxed()
}
