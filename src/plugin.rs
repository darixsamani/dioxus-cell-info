//! The [`CellInfo`] client: the Rust equivalent of the `CellInfo` class of `flutter_cell_info`.

use crate::error::Result;
use crate::models::*;
use crate::platform::{default_backend, Backend, Platform};
use std::fmt;
use std::sync::Arc;

/// Handle to the platform telephony stack. Cheap to clone and thread-safe.
///
/// | Flutter (`CellInfo.`)  | Rust                                   |
/// |------------------------|----------------------------------------|
/// | `getCellInfo`          | [`get_cell_info`](Self::get_cell_info) |
/// | `getSIMInfo`           | [`get_sim_info`](Self::get_sim_info)   |
/// | `sharedPreference`     | [`get_cached_cell_info`](Self::get_cached_cell_info) |
///
/// Every call is **blocking** (a JNI round trip on Android): from an async
/// context prefer the [`use_cell_info`](crate::use_cell_info) hook, which
/// moves the work to a blocking thread.
#[derive(Clone)]
pub struct CellInfo {
    backend: Arc<dyn Backend>,
}

impl fmt::Debug for CellInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CellInfo")
            .field("platform", &self.platform())
            .finish()
    }
}

impl PartialEq for CellInfo {
    /// Two handles are equal when they share the same backend (handy for component props).
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.backend, &other.backend)
    }
}

impl Default for CellInfo {
    fn default() -> Self {
        Self::new()
    }
}

impl CellInfo {
    /// Creates the client for the current target. On Android the Kotlin plugin
    /// is instantiated lazily, on the first call.
    pub fn new() -> Self {
        Self {
            backend: Arc::from(default_backend()),
        }
    }

    /// Active backend.
    pub fn platform(&self) -> Platform {
        self.backend.platform()
    }

    /// `false` when every call would return [`Error::Unsupported`](crate::Error::Unsupported).
    pub fn is_supported(&self) -> bool {
        self.platform() != Platform::Unsupported
    }

    /// Current state of the runtime permissions.
    pub fn check_permissions(&self) -> Result<PermissionStatus> {
        self.backend.check_permissions()
    }

    /// Shows the system permission dialog (location + phone state). Returns
    /// immediately: poll [`check_permissions`](Self::check_permissions) for the answer.
    pub fn request_permissions(&self) -> Result<()> {
        self.backend.request_permissions()
    }

    /// Serving, secondary and neighbouring cells of every technology.
    pub fn get_cell_info(&self) -> Result<CellsResponse> {
        let mut cells = self.backend.cell_info()?;
        cells.normalize(now_ms());
        Ok(cells)
    }

    /// The last response stored by the native side, if any
    /// (`sharedPreference` in the Flutter plugin).
    pub fn get_cached_cell_info(&self) -> Result<Option<CellsResponse>> {
        let cached = self.backend.cached_cell_info()?;
        Ok(cached.map(|mut c| {
            c.normalize(now_ms());
            c
        }))
    }

    /// Active SIM cards.
    pub fn get_sim_info(&self) -> Result<SimInfoResponse> {
        self.backend.sim_info()
    }

    /// Operator, network type, NSA state and carrier aggregation of the data SIM.
    pub fn get_service_info(&self) -> Result<ServiceInfo> {
        self.backend.service_info()
    }

    /// Device model and Android version.
    pub fn get_device_info(&self) -> Result<DeviceInfo> {
        self.backend.device_info()
    }

    /// Starts GPS / network location updates (needed for [`get_location`](Self::get_location)).
    pub fn start_location_updates(&self, options: LocationOptions) -> Result<()> {
        self.backend.start_location(&options)
    }

    /// Stops location updates.
    pub fn stop_location_updates(&self) -> Result<()> {
        self.backend.stop_location()
    }

    /// Latest location fix, if any.
    pub fn get_location(&self) -> Result<Option<Location>> {
        self.backend.location()
    }

    /// Cells + SIMs + service state + location in one call: one drive-test sample.
    pub fn get_snapshot(&self) -> Result<Snapshot> {
        let mut snapshot = self.backend.snapshot()?;
        snapshot.normalize();
        Ok(snapshot)
    }

    /// Writes `contents` to `<app external files>/drive-tests/<name>` and
    /// returns the absolute path (no storage permission needed).
    pub fn export_file(&self, name: &str, contents: &str) -> Result<String> {
        self.backend.export_file(name, contents)
    }

    /// Opens the system share sheet with a text payload.
    pub fn share_text(&self, subject: &str, text: &str) -> Result<()> {
        self.backend.share_text(subject, text)
    }
}
