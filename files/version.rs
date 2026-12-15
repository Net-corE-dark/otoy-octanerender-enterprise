//! Static build info for Otoy Octanerender Enterprise.

pub const BUILD_VERSION: &str  = "v4.7.24";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "731b72548abb";
pub const BUILD_TIMESTAMP: u64 = 1768135956;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Otoy Octanerender Enterprise", BUILD_VERSION, BUILD_CHANNEL)
}
