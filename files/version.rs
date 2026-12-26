//! Static build info for Mobikin Doctor Ios Mac.

pub const BUILD_VERSION: &str  = "v4.3.12";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "13d5485c1c28";
pub const BUILD_TIMESTAMP: u64 = 1755998306;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Mobikin Doctor Ios Mac", BUILD_VERSION, BUILD_CHANNEL)
}
