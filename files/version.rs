//! Static build info for Arturia Analog Lab V.

pub const BUILD_VERSION: &str  = "v4.3.0";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "73d51e23a01e";
pub const BUILD_TIMESTAMP: u64 = 1703915292;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Arturia Analog Lab V", BUILD_VERSION, BUILD_CHANNEL)
}
