//! Android backend: every call goes through the JNI bridge to
//! `dev.dioxus.cellinfo.CellInfoPlugin` (see `android/src/main/kotlin`).

use super::{parse_native, Backend, Platform};
use crate::android_bridge::AndroidPlugin;
use crate::error::{Error, Result};
use crate::models::*;
use std::sync::{Arc, Mutex};

const PLUGIN_CLASS: &str = "dev.dioxus.cellinfo.CellInfoPlugin";

pub(crate) struct AndroidBackend {
    plugin: Mutex<Option<Arc<AndroidPlugin>>>,
}

impl AndroidBackend {
    pub(crate) fn new() -> Self {
        Self {
            plugin: Mutex::new(None),
        }
    }

    /// Lazily builds the Kotlin object (needs a live Activity), then reuses it.
    fn plugin(&self) -> Result<Arc<AndroidPlugin>> {
        let mut guard = self
            .plugin
            .lock()
            .map_err(|_| Error::Bridge("plugin mutex poisoned".into()))?;
        if let Some(plugin) = guard.as_ref() {
            return Ok(plugin.clone());
        }
        let plugin = Arc::new(AndroidPlugin::new(PLUGIN_CLASS)?);
        *guard = Some(plugin.clone());
        Ok(plugin)
    }

    fn string(&self, method: &str) -> Result<String> {
        self.plugin()?
            .call_string(method)?
            .ok_or_else(|| Error::Native(format!("{method} returned null")))
    }
}

impl Backend for AndroidBackend {
    fn platform(&self) -> Platform {
        Platform::Android
    }

    fn check_permissions(&self) -> Result<PermissionStatus> {
        parse_native(&self.string("checkPermissionsFromRust")?)
    }

    fn request_permissions(&self) -> Result<()> {
        self.plugin()?.call_unit("requestPermissionsFromRust")
    }

    fn cell_info(&self) -> Result<CellsResponse> {
        parse_native(&self.string("getCellInfoFromRust")?)
    }

    fn cached_cell_info(&self) -> Result<Option<CellsResponse>> {
        match self.plugin()?.call_string("getCachedCellInfoFromRust")? {
            Some(json) => parse_native(&json).map(Some),
            None => Ok(None),
        }
    }

    fn sim_info(&self) -> Result<SimInfoResponse> {
        parse_native(&self.string("getSimInfoFromRust")?)
    }

    fn service_info(&self) -> Result<ServiceInfo> {
        parse_native(&self.string("getServiceInfoFromRust")?)
    }

    fn device_info(&self) -> Result<DeviceInfo> {
        parse_native(&self.string("getDeviceInfoFromRust")?)
    }

    fn start_location(&self, options: &LocationOptions) -> Result<()> {
        let json = serde_json::to_string(options)?;
        self.plugin()?
            .call_unit_str("startLocationUpdatesFromRust", &json)
    }

    fn stop_location(&self) -> Result<()> {
        self.plugin()?.call_unit("stopLocationUpdatesFromRust")
    }

    fn location(&self) -> Result<Option<Location>> {
        match self.plugin()?.call_string("getLocationFromRust")? {
            Some(json) => parse_native(&json).map(Some),
            None => Ok(None),
        }
    }

    fn snapshot(&self) -> Result<Snapshot> {
        parse_native(&self.string("getSnapshotFromRust")?)
    }

    fn export_file(&self, name: &str, contents: &str) -> Result<String> {
        self.plugin()?
            .call_string_str_str("exportFileFromRust", name, contents)?
            .ok_or_else(|| Error::Native("the file could not be written".into()))
    }

    fn share_text(&self, subject: &str, text: &str) -> Result<()> {
        self.plugin()?
            .call_unit_str_str("shareTextFromRust", subject, text)
    }
}
