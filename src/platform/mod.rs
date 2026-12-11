//! Platform backends: Android (JNI + Kotlin), simulated data, or nothing.

use crate::error::{Error, Result};
use crate::models::*;
use serde::de::DeserializeOwned;

#[cfg(target_os = "android")]
mod android;
#[cfg(all(not(target_os = "android"), feature = "mock"))]
mod mock;
#[cfg(all(not(target_os = "android"), not(feature = "mock")))]
mod unsupported;

/// Which backend is active.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Platform {
    /// Real data from the Android telephony stack.
    Android,
    /// Simulated data (`mock` feature, non-Android targets only).
    Mock,
    /// No backend: every call returns [`Error::Unsupported`].
    Unsupported,
}

pub(crate) trait Backend: Send + Sync {
    fn platform(&self) -> Platform;
    fn check_permissions(&self) -> Result<PermissionStatus>;
    fn request_permissions(&self) -> Result<()>;
    fn cell_info(&self) -> Result<CellsResponse>;
    fn cached_cell_info(&self) -> Result<Option<CellsResponse>>;
    fn sim_info(&self) -> Result<SimInfoResponse>;
    fn service_info(&self) -> Result<ServiceInfo>;
    fn device_info(&self) -> Result<DeviceInfo>;
    fn start_location(&self, options: &LocationOptions) -> Result<()>;
    fn stop_location(&self) -> Result<()>;
    fn location(&self) -> Result<Option<Location>>;
    fn export_file(&self, name: &str, contents: &str) -> Result<String>;
    fn share_text(&self, subject: &str, text: &str) -> Result<()>;

    /// Cells + SIMs + service + location. Backends may override it with a
    /// single native round trip.
    fn snapshot(&self) -> Result<Snapshot> {
        Ok(Snapshot {
            timestamp: now_ms(),
            cells: self.cell_info()?,
            sims: self.sim_info().map(|s| s.sim_info_list).unwrap_or_default(),
            service: self.service_info().ok(),
            location: self.location().ok().flatten(),
        })
    }
}

#[cfg(target_os = "android")]
pub(crate) fn default_backend() -> Box<dyn Backend> {
    Box::new(android::AndroidBackend::new())
}

#[cfg(all(not(target_os = "android"), feature = "mock"))]
pub(crate) fn default_backend() -> Box<dyn Backend> {
    Box::new(mock::MockBackend::new())
}

#[cfg(all(not(target_os = "android"), not(feature = "mock")))]
pub(crate) fn default_backend() -> Box<dyn Backend> {
    Box::new(unsupported::UnsupportedBackend)
}

/// Parses a JSON document produced by the Kotlin side, turning its
/// `{"error": "..."}` envelope into [`Error::Native`].
#[allow(dead_code)]
pub(crate) fn parse_native<T: DeserializeOwned>(json: &str) -> Result<T> {
    #[derive(serde::Deserialize)]
    struct Envelope {
        error: String,
    }
    if json.trim_start().starts_with("{\"error\"") {
        if let Ok(env) = serde_json::from_str::<Envelope>(json) {
            return Err(Error::Native(env.error));
        }
    }
    Ok(serde_json::from_str(json)?)
}
