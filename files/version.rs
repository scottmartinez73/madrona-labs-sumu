//! Static build info for Madrona Labs Sumu.

pub const BUILD_VERSION: &str  = "v2.6.3";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "8974d53ab81e";
pub const BUILD_TIMESTAMP: u64 = 1783483543;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Madrona Labs Sumu", BUILD_VERSION, BUILD_CHANNEL)
}
