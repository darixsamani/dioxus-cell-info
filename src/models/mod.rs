//! Data model, shaped after the `flutter_cell_info` plugin.

mod cell_data;
mod cell_type;
mod cells;
mod common;
mod misc;
mod response;

pub use cell_data::CellData;
pub use cell_type::{CellType, Metric};
pub use cells::*;
pub use common::{Band, CellKind, ConnectionStatus, Generation, Network};
pub use misc::{
    DeviceInfo, Location, LocationOptions, PermissionStatus, ServiceInfo, SimInfo, SimInfoResponse,
    Snapshot,
};
pub use response::CellsResponse;

pub(crate) use misc::now_ms;
