//! Offline channel configuration for the Aesir build, which never contacts Warp's servers.

use url::{Host, Url};

use super::{ChannelConfig, OzConfig, WarpServerConfig};
use crate::AppId;

/// Discard-port address on loopback: nothing listens here, so every request fails fast.
pub const OFFLINE_HTTP_URL: &str = "http://127.0.0.1:9";
pub const OFFLINE_WS_URL: &str = "ws://127.0.0.1:9";

impl WarpServerConfig {
    pub fn offline() -> Self {
        Self {
            server_root_url: OFFLINE_HTTP_URL.into(),
            prewarmed_sandbox_control_url: None,
            rtc_server_url: OFFLINE_WS_URL.into(),
            session_sharing_server_url: None,
            firebase_auth_api_key: "".into(),
            iap_config: None,
        }
    }
}

impl OzConfig {
    pub fn offline() -> Self {
        Self {
            oz_root_url: OFFLINE_HTTP_URL.into(),
            workload_audience_url: None,
        }
    }
}

impl ChannelConfig {
    pub fn aesir() -> Self {
        Self {
            app_id: AppId::new("dev", "aesir", "Aesir"),
            logfile_name: "aesir.log".into(),
            server_config: WarpServerConfig::offline(),
            oz_config: OzConfig::offline(),
            telemetry_config: None,
            autoupdate_config: None,
            crash_reporting_config: None,
            mcp_static_config: None,
        }
    }
}

/// Whether `url` parses and its host is `localhost` or a loopback IP address.
pub(super) fn is_loopback_url(url: &str) -> bool {
    let Ok(url) = Url::parse(url) else {
        return false;
    };
    match url.host() {
        Some(Host::Domain(domain)) => domain.eq_ignore_ascii_case("localhost"),
        Some(Host::Ipv4(ip)) => ip.is_loopback(),
        Some(Host::Ipv6(ip)) => ip.is_loopback(),
        None => false,
    }
}

/// Whether `host` belongs to a service the Aesir build must never contact: Warp, Google APIs
/// (including Firebase identity), Firebase hosting, RudderStack or Sentry.
pub fn is_forbidden_remote_host(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let is_domain_or_subdomain = |domain: &str| {
        host == domain
            || host
                .strip_suffix(domain)
                .is_some_and(|prefix| prefix.ends_with('.'))
    };
    [
        "warp.dev",
        "googleapis.com",
        "firebaseio.com",
        "firebaseapp.com",
        "sentry.io",
    ]
    .into_iter()
    .any(is_domain_or_subdomain)
        || host.contains("rudderstack")
}

#[cfg(all(test, not(feature = "test-util")))]
#[path = "aesir_tests.rs"]
mod tests;
