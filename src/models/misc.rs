//! SIMs, service state, device, GPS, permissions and the combined [`Snapshot`].

use super::response::CellsResponse;
use serde::{Deserialize, Serialize};

/// One active SIM (`SubscriptionInfo`). Mirrors `SimInfoList` of the Flutter plugin.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SimInfo {
    /// Carrier name reported by the SIM.
    pub carrier_name: Option<String>,
    /// Name displayed in the system settings.
    pub display_name: Option<String>,
    /// Mobile Country Code (string, unlike the Flutter plugin which used an int).
    pub mcc: Option<String>,
    /// Mobile Network Code, leading zeros preserved.
    pub mnc: Option<String>,
    /// Phone number, when the platform exposes it.
    pub subscription_info_number: Option<String>,
    /// Physical slot index (0, 1...).
    pub sim_slot_index: Option<i32>,
    /// Android subscription id, matches `subscription_id` of cells.
    pub subscription_id: Option<i32>,
    /// ISO country code of the SIM.
    pub country_iso: Option<String>,
}

/// Result of [`CellInfo::get_sim_info`](crate::CellInfo::get_sim_info).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SimInfoResponse {
    /// Active SIMs.
    pub sim_info_list: Vec<SimInfo>,
}

/// Network-level state of the default data SIM (`TelephonyManager` + `ServiceState`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ServiceInfo {
    /// Registered operator name (`networkOperatorName`).
    pub operator_name: Option<String>,
    /// Registered operator `MCCMNC` (`networkOperator`).
    pub operator_numeric: Option<String>,
    /// Home operator name read from the SIM.
    pub sim_operator_name: Option<String>,
    /// Data network type as Android names it (`"LTE"`, `"NR"`, `"HSPAP"`, `"EDGE"`...).
    pub data_network_type: Option<String>,
    /// Voice network type.
    pub voice_network_type: Option<String>,
    /// `true` while roaming.
    pub is_roaming: Option<bool>,
    /// 5G NSA state (`"CONNECTED"`, `"NOT_RESTRICTED"`, `"RESTRICTED"`, `"NONE"`), Android 11+.
    pub nr_state: Option<String>,
    /// `true` when several component carriers are aggregated (LTE-A).
    pub carrier_aggregation: Option<bool>,
    /// Bandwidth in kHz of every aggregated carrier.
    pub cell_bandwidths: Vec<i32>,
}

/// Device identification.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DeviceInfo {
    /// `Build.MANUFACTURER`.
    pub manufacturer: Option<String>,
    /// `Build.BRAND`.
    pub brand: Option<String>,
    /// `Build.MODEL`.
    pub model: Option<String>,
    /// `Build.DEVICE`.
    pub device: Option<String>,
    /// `Build.PRODUCT`.
    pub product: Option<String>,
    /// `Build.HARDWARE`.
    pub hardware: Option<String>,
    /// Android version (`"14"`).
    pub release: Option<String>,
    /// API level.
    pub sdk_int: Option<i32>,
    /// `Build.DISPLAY`.
    pub display: Option<String>,
}

/// A GPS / network location fix.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Location {
    /// Latitude in decimal degrees.
    pub latitude: f64,
    /// Longitude in decimal degrees.
    pub longitude: f64,
    /// Altitude in metres.
    pub altitude: Option<f64>,
    /// Horizontal accuracy in metres.
    pub accuracy: Option<f64>,
    /// Speed in m/s.
    pub speed: Option<f64>,
    /// Bearing in degrees.
    pub bearing: Option<f64>,
    /// `"gps"`, `"network"`, `"fused"`...
    pub provider: Option<String>,
    /// Fix time, Unix ms.
    pub timestamp: i64,
}

impl Location {
    /// Speed in km/h.
    pub fn speed_kmh(&self) -> Option<f64> {
        self.speed.map(|s| s * 3.6)
    }
}

/// Options of [`CellInfo::start_location_updates`](crate::CellInfo::start_location_updates).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocationOptions {
    /// Minimum time between two fixes, in milliseconds.
    pub min_time_ms: u64,
    /// Minimum distance between two fixes, in metres.
    pub min_distance_m: f32,
}

impl Default for LocationOptions {
    fn default() -> Self {
        Self {
            min_time_ms: 1000,
            min_distance_m: 0.0,
        }
    }
}

/// Runtime permissions needed by the plugin.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PermissionStatus {
    /// `ACCESS_FINE_LOCATION`: required for cell identities and GPS.
    pub fine_location: bool,
    /// `ACCESS_COARSE_LOCATION`.
    pub coarse_location: bool,
    /// `READ_PHONE_STATE`: required for SIMs and network type.
    pub phone_state: bool,
}

impl PermissionStatus {
    /// Everything granted.
    pub fn all_granted(&self) -> bool {
        self.fine_location && self.coarse_location && self.phone_state
    }

    /// Enough to read cell identities (`getAllCellInfo()`).
    pub fn can_read_cells(&self) -> bool {
        self.fine_location && self.phone_state
    }
}

/// Everything a drive test needs for one measurement point, gathered in a
/// single native call: cells + SIMs + service state + location.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Snapshot {
    /// Unix time (ms).
    pub timestamp: i64,
    /// Cells.
    pub cells: CellsResponse,
    /// Active SIMs.
    pub sims: Vec<SimInfo>,
    /// Default data SIM service state.
    pub service: Option<ServiceInfo>,
    /// Last known location.
    pub location: Option<Location>,
}

impl Snapshot {
    /// Normalizes the cells and copies the device location into every flat record.
    pub fn normalize(&mut self) {
        if self.timestamp == 0 {
            self.timestamp = now_ms();
        }
        self.cells.normalize(self.timestamp);
        if let Some(loc) = &self.location {
            for d in &mut self.cells.cell_data_list {
                d.latitude.get_or_insert(loc.latitude);
                d.longitude.get_or_insert(loc.longitude);
            }
        }
    }

    /// Name of the operator serving the device: service state first, then the SIM list.
    pub fn operator_name(&self) -> Option<String> {
        self.service
            .as_ref()
            .and_then(|s| s.operator_name.clone())
            .or_else(|| self.sims.first().and_then(|s| s.carrier_name.clone()))
    }
}

/// Current Unix time in milliseconds.
pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
