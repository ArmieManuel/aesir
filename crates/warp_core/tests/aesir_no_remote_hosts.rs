//! Guards the Aesir build against hard-coded remote hosts outside `ChannelState`.
//!
//! Every source line that spells out a Warp, Google API, RudderStack or Sentry URL must sit in a
//! file listed in `ALLOWED`, with the reason it is acceptable. Skipped on purpose: `target/`,
//! `tests/` directories, `*_tests.rs` files, `specs/` directories, and comment lines.

use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;

const USER_CLICKED_LINK: &str = "user-clicked link";
const GUARDED: &str = "guarded";
const NOT_USED_BY_AESIR: &str = "not used by aesir binary";
/// Strings that are not requests: user agents, origin comparisons, type identifiers, keys, and
/// shell snippets that are printed for the user to run.
const INERT_STRING: &str = "inert string";
const GUARDED_ELSEWHERE_PREFIX: &str = "guarded elsewhere: ";
const GUARDED_ELSEWHERE_FETCH_AUTH_TOKENS: &str =
    "guarded elsewhere: warp_server_client session.rs fetch_auth_tokens";

/// (path relative to the repo root, reason). Paths use `/` separators.
const ALLOWED: &[(&str, &str)] = &[
    (
        "app/src/ai/agent_management/cloud_setup_guide_view.rs",
        USER_CLICKED_LINK,
    ),
    ("app/src/ai/agent_sdk/ambient.rs", USER_CLICKED_LINK),
    ("app/src/ai/agent_sdk/driver.rs", USER_CLICKED_LINK),
    ("app/src/ai/agent_tips.rs", USER_CLICKED_LINK),
    ("app/src/ai/auth_secret_types.rs", USER_CLICKED_LINK),
    (
        "app/src/ai/blocklist/agent_view/zero_state_block.rs",
        USER_CLICKED_LINK,
    ),
    ("app/src/ai/blocklist/block.rs", USER_CLICKED_LINK),
    ("app/src/ai/blocklist/block/cli.rs", USER_CLICKED_LINK),
    (
        "app/src/ai/blocklist/telemetry_banner.rs",
        USER_CLICKED_LINK,
    ),
    ("app/src/ai/cloud_environments/mod.rs", USER_CLICKED_LINK),
    ("app/src/ai/geap_credentials.rs", GUARDED),
    ("app/src/auth/auth_view_body.rs", USER_CLICKED_LINK),
    (
        "app/src/auth/auth_view_shared_helpers.rs",
        USER_CLICKED_LINK,
    ),
    (
        "app/src/auth/login_failure_notification.rs",
        USER_CLICKED_LINK,
    ),
    ("app/src/auth/login_slide.rs", USER_CLICKED_LINK),
    ("app/src/autoupdate/linux.rs", INERT_STRING),
    ("app/src/drive/import/modal_body.rs", USER_CLICKED_LINK),
    ("app/src/launch_configs/save_modal.rs", USER_CLICKED_LINK),
    ("app/src/pane_group/mod.rs", USER_CLICKED_LINK),
    (
        "app/src/resource_center/section_views/changelog_section.rs",
        USER_CLICKED_LINK,
    ),
    ("app/src/resource_center/sections.rs", USER_CLICKED_LINK),
    (
        "app/src/server/server_api/harness_usage/wire.rs",
        INERT_STRING,
    ),
    ("app/src/settings_view/admin_actions.rs", USER_CLICKED_LINK),
    (
        "app/src/settings_view/agent_profiles_page.rs",
        USER_CLICKED_LINK,
    ),
    (
        "app/src/settings_view/appearance_page.rs",
        USER_CLICKED_LINK,
    ),
    (
        "app/src/settings_view/features/external_editor.rs",
        USER_CLICKED_LINK,
    ),
    ("app/src/settings_view/features_page.rs", USER_CLICKED_LINK),
    ("app/src/settings_view/knowledge_page.rs", USER_CLICKED_LINK),
    ("app/src/settings_view/main_page.rs", USER_CLICKED_LINK),
    (
        "app/src/settings_view/mcp_servers/list_page.rs",
        USER_CLICKED_LINK,
    ),
    (
        "app/src/settings_view/platform/create_api_key_modal.rs",
        USER_CLICKED_LINK,
    ),
    ("app/src/settings_view/platform_page.rs", USER_CLICKED_LINK),
    ("app/src/settings_view/privacy_page.rs", USER_CLICKED_LINK),
    ("app/src/settings_view/referrals_page.rs", USER_CLICKED_LINK),
    (
        "app/src/settings_view/warp_agent_page.rs",
        USER_CLICKED_LINK,
    ),
    (
        "app/src/settings_view/warp_drive_page.rs",
        USER_CLICKED_LINK,
    ),
    ("app/src/settings_view/warpify_page.rs", USER_CLICKED_LINK),
    (
        "app/src/terminal/enable_auto_reload_modal.rs",
        USER_CLICKED_LINK,
    ),
    ("app/src/terminal/view.rs", USER_CLICKED_LINK),
    (
        "app/src/terminal/view/ambient_agent/first_time_setup.rs",
        USER_CLICKED_LINK,
    ),
    (
        "app/src/terminal/view/ambient_agent/tips.rs",
        USER_CLICKED_LINK,
    ),
    (
        "app/src/terminal/view/block_onboarding/onboarding_prompt_block.rs",
        USER_CLICKED_LINK,
    ),
    ("app/src/terminal/view/open_in_warp.rs", USER_CLICKED_LINK),
    (
        "app/src/terminal/view/shell_terminated_banner.rs",
        USER_CLICKED_LINK,
    ),
    ("app/src/terminal/warpify/render.rs", USER_CLICKED_LINK),
    ("app/src/user_config/mod.rs", USER_CLICKED_LINK),
    ("app/src/util/links.rs", USER_CLICKED_LINK),
    ("app/src/wasm_nux_dialog.rs", NOT_USED_BY_AESIR),
    ("app/src/workflows/categories.rs", USER_CLICKED_LINK),
    (
        "app/src/workspace/hoa_onboarding/hoa_onboarding_flow.rs",
        USER_CLICKED_LINK,
    ),
    ("app/src/workspace/view.rs", USER_CLICKED_LINK),
    (
        "app/src/workspace/view/agent_cli_launch_modal/view.rs",
        USER_CLICKED_LINK,
    ),
    (
        "app/src/workspace/view/build_plan_migration_modal.rs",
        USER_CLICKED_LINK,
    ),
    (
        "app/src/workspace/view/launch_modal/oz_launch.rs",
        USER_CLICKED_LINK,
    ),
    (
        "app/src/workspace/view/openwarp_launch_modal/view.rs",
        USER_CLICKED_LINK,
    ),
    (
        "app/src/workspace/view/orchestration_launch_modal/view.rs",
        USER_CLICKED_LINK,
    ),
    ("crates/app-installation-detection/src/lib.rs", INERT_STRING),
    ("crates/managed_secrets/src/gcp.rs", NOT_USED_BY_AESIR),
    ("crates/mcp/src/runtime.rs", INERT_STRING),
    (
        "crates/onboarding/src/slides/theme_picker_slide.rs",
        USER_CLICKED_LINK,
    ),
    ("crates/warp_cli/src/lib.rs", USER_CLICKED_LINK),
    ("crates/warp_core/src/channel/config.rs", NOT_USED_BY_AESIR),
    (
        "crates/warp_server_auth/src/credentials.rs",
        GUARDED_ELSEWHERE_FETCH_AUTH_TOKENS,
    ),
    ("crates/warp_server_client/src/iap.rs", GUARDED),
    ("crates/warp_server_client/src/public_api.rs", INERT_STRING),
    (
        "crates/warpui/src/rendering/wgpu/resources.rs",
        USER_CLICKED_LINK,
    ),
    (
        "crates/warpui_extras/src/secure_storage/linux.rs",
        INERT_STRING,
    ),
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn is_skipped_dir(name: &str) -> bool {
    matches!(name, "target" | "tests" | "specs")
}

fn collect_rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if !is_skipped_dir(&name) {
                collect_rust_files(&path, out);
            }
        } else if name.ends_with(".rs") && !name.ends_with("_tests.rs") {
            out.push(path);
        }
    }
}

fn source_roots() -> Vec<PathBuf> {
    let root = repo_root();
    let mut roots = vec![root.join("app/src")];
    if let Ok(entries) = fs::read_dir(root.join("crates")) {
        let mut crate_dirs: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        crate_dirs.sort();
        roots.extend(crate_dirs.into_iter().map(|p| p.join("src")));
    }
    roots
}

#[test]
fn no_unlisted_remote_hosts_in_source() {
    let pattern = Regex::new(
        r#"https?://[^"]*(warp\.dev|googleapis\.com|rudderstack|sentry\.io)|wss://[^"]*warp\.dev"#,
    )
    .unwrap();
    let root = repo_root().canonicalize().unwrap();

    let mut files = Vec::new();
    for source_root in source_roots() {
        collect_rust_files(&source_root, &mut files);
    }

    let mut hits = Vec::new();
    for file in files {
        let relative = file
            .canonicalize()
            .unwrap()
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let relative = relative.trim_start_matches("//?/").to_string();
        if ALLOWED.iter().any(|(path, _)| *path == relative) {
            continue;
        }
        let Ok(text) = fs::read_to_string(&file) else {
            continue;
        };
        for (index, line) in text.lines().enumerate() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            if pattern.is_match(line) {
                hits.push(format!("{relative}:{}: {}", index + 1, line.trim()));
            }
        }
    }

    assert!(
        hits.is_empty(),
        "{} unlisted remote host references:\n{}",
        hits.len(),
        hits.join("\n")
    );
}

#[test]
fn allowlist_reasons_are_known_and_paths_exist() {
    let root = repo_root();
    for (path, reason) in ALLOWED {
        assert!(
            [USER_CLICKED_LINK, GUARDED, INERT_STRING, NOT_USED_BY_AESIR].contains(reason)
                || reason.starts_with(GUARDED_ELSEWHERE_PREFIX),
            "unknown allowlist reason {reason:?} for {path}"
        );
        assert!(root.join(path).is_file(), "stale allowlist entry {path}");
    }
}
