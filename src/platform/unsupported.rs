use super::{Backend, Platform};
use crate::error::{Error, Result};
use crate::models::*;

pub(crate) struct UnsupportedBackend;

impl Backend for UnsupportedBackend {
    fn platform(&self) -> Platform {
        Platform::Unsupported
    }
    fn check_permissions(&self) -> Result<PermissionStatus> {
        Err(Error::Unsupported)
    }
    fn request_permissions(&self) -> Result<()> {
        Err(Error::Unsupported)
    }
    fn cell_info(&self) -> Result<CellsResponse> {
        Err(Error::Unsupported)
    }
    fn cached_cell_info(&self) -> Result<Option<CellsResponse>> {
        Err(Error::Unsupported)
    }
    fn sim_info(&self) -> Result<SimInfoResponse> {
        Err(Error::Unsupported)
    }
    fn service_info(&self) -> Result<ServiceInfo> {
        Err(Error::Unsupported)
    }
    fn device_info(&self) -> Result<DeviceInfo> {
        Err(Error::Unsupported)
    }
    fn start_location(&self, _: &LocationOptions) -> Result<()> {
        Err(Error::Unsupported)
    }
    fn stop_location(&self) -> Result<()> {
        Err(Error::Unsupported)
    }
    fn location(&self) -> Result<Option<Location>> {
        Err(Error::Unsupported)
    }
    fn export_file(&self, _: &str, _: &str) -> Result<String> {
        Err(Error::Unsupported)
    }
    fn share_text(&self, _: &str, _: &str) -> Result<()> {
        Err(Error::Unsupported)
    }
}
