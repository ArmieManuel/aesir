use parking_lot::{Mutex, MutexGuard};

use super::{OFFLINE_HTTP_URL, is_forbidden_remote_host, is_loopback_url};
use crate::AppId;
use crate::channel::{Channel, ChannelConfig, ChannelState};

/// Serializes tests that mutate the process-global channel state and restores it on drop.
static STATE_LOCK: Mutex<()> = Mutex::new(());

struct StateGuard(#[allow(dead_code)] MutexGuard<'static, ()>);

impl StateGuard {
    fn with(config: ChannelConfig) -> Self {
        let guard = STATE_LOCK.lock();
        ChannelState::set(ChannelState::new(Channel::Oss, config));
        Self(guard)
    }
}

impl Drop for StateGuard {
    fn drop(&mut self) {
        ChannelState::set(ChannelState::init());
    }
}

fn collect_strings(value: &serde_json::Value, out: &mut Vec<String>) {
    match value {
        serde_json::Value::String(s) => out.push(s.to_lowercase()),
        serde_json::Value::Array(items) => items.iter().for_each(|v| collect_strings(v, out)),
        serde_json::Value::Object(map) => map.values().for_each(|v| collect_strings(v, out)),
        serde_json::Value::Null | serde_json::Value::Bool(_) | serde_json::Value::Number(_) => {}
    }
}

#[test]
fn aesir_config_has_no_remote_hosts() {
    let config = ChannelConfig::aesir();
    // Field names such as `firebase_auth_api_key` are expected, so only values are scanned.
    let mut values = Vec::new();
    collect_strings(&serde_json::to_value(&config).unwrap(), &mut values);
    for forbidden in [
        "warp.dev",
        "googleapis",
        "firebase",
        "rudderstack",
        "sentry",
    ] {
        assert!(
            !values.iter().any(|v| v.contains(forbidden)),
            "aesir config has a value mentioning {forbidden}: {values:?}"
        );
    }
    assert!(config.server_config.firebase_auth_api_key.is_empty());
}

#[test]
fn aesir_config_disables_telemetry_crash_autoupdate() {
    let config = ChannelConfig::aesir();
    assert!(config.telemetry_config.is_none());
    assert!(config.autoupdate_config.is_none());
    assert!(config.crash_reporting_config.is_none());
    assert!(config.mcp_static_config.is_none());
}

#[test]
fn aesir_app_id_is_distinct_from_warp() {
    assert_ne!(
        ChannelConfig::aesir().app_id.to_string(),
        AppId::new("dev", "warp", "WarpOss").to_string()
    );
}

#[test]
fn cloud_disabled_when_offline_config_set() {
    let _state = StateGuard::with(ChannelConfig::aesir());
    assert!(ChannelState::is_cloud_disabled());
}

#[test]
fn cloud_enabled_for_production_config() {
    let _guard = STATE_LOCK.lock();
    ChannelState::set(ChannelState::init());
    assert!(!ChannelState::is_cloud_disabled());
}

#[test]
fn override_rejects_non_loopback_when_cloud_disabled() {
    let _state = StateGuard::with(ChannelConfig::aesir());
    assert!(ChannelState::override_server_root_url("https://app.warp.dev").is_err());
    assert!(ChannelState::override_ws_server_url("wss://rtc.app.warp.dev").is_err());
    assert!(
        ChannelState::override_session_sharing_server_url("wss://sessions.app.warp.dev").is_err()
    );
    assert_eq!(ChannelState::server_root_url(), OFFLINE_HTTP_URL);
    assert!(ChannelState::override_server_root_url("http://localhost:8080").is_ok());
}

#[test]
fn loopback_detection_rejects_lookalike_hosts() {
    assert!(is_loopback_url("http://127.0.0.1:9"));
    assert!(is_loopback_url("http://[::1]:8080"));
    assert!(!is_loopback_url("http://localhost.evil.com"));
    assert!(!is_loopback_url("http://127.0.0.1.evil.com"));
    assert!(!is_loopback_url("not a url"));
}

#[test]
fn forbidden_remote_hosts_are_matched_by_domain() {
    for host in [
        "app.warp.dev",
        "WARP.DEV.",
        "oz.warp.dev",
        "identitytoolkit.googleapis.com",
        "securetoken.googleapis.com",
        "o123.ingest.sentry.io",
        "hosted.rudderstack.com",
    ] {
        assert!(is_forbidden_remote_host(host), "{host} should be forbidden");
    }
}

#[test]
fn other_hosts_are_not_forbidden() {
    for host in [
        "api.github.com",
        "github.com",
        "auth.x.ai",
        "warp.dev.evil.com",
        "notwarp.dev",
        "localhost",
        "127.0.0.1",
    ] {
        assert!(!is_forbidden_remote_host(host), "{host} should be allowed");
    }
}

#[test]
fn cloud_disabled_hides_shared_session_context_flag() {
    use crate::context_flag::ContextFlag;

    let _guard = StateGuard::with(ChannelConfig::aesir());
    assert!(!ContextFlag::CreateSharedSession.is_enabled());
}
