//! Static build info for Epa Swmm.

pub const BUILD_VERSION: &str  = "v3.4.8";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "fe4abcb4c381";
pub const BUILD_TIMESTAMP: u64 = 1784591157;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Epa Swmm", BUILD_VERSION, BUILD_CHANNEL)
}
