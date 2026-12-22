//! Static build info for Universal Audio Manley Vox Box.

pub const BUILD_VERSION: &str  = "v2.4.15";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "a15e690cc9d4";
pub const BUILD_TIMESTAMP: u64 = 1758680658;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Universal Audio Manley Vox Box", BUILD_VERSION, BUILD_CHANNEL)
}
