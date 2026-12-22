//! Static build info for Arturia Arp 2600 V.

pub const BUILD_VERSION: &str  = "v3.6.13";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "6274df689ccf";
pub const BUILD_TIMESTAMP: u64 = 1733275994;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Arturia Arp 2600 V", BUILD_VERSION, BUILD_CHANNEL)
}
