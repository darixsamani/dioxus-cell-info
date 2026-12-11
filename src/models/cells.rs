//! One struct per radio technology (cell identity + signal strength).
//!
//! JSON keys follow the `flutter_cell_info` plugin (`bandLTE`, `signalNR`...),
//! while the Rust field names are the idiomatic short ones (`band`, `signal`).

use super::common::{Band, ConnectionStatus, Network};
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------- GSM (2G)

/// GSM signal measurements.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GsmSignal {
    /// RSSI in dBm.
    pub rssi: Option<i32>,
    /// Bit error rate (0-7, 99 = unknown).
    pub bit_error_rate: Option<i32>,
    /// Timing advance (0-63), roughly 550 m per step.
    pub timing_advance: Option<i32>,
    /// Signal strength in dBm.
    pub dbm: Option<i32>,
    /// Signal strength as ASU.
    pub rssi_asu: Option<i32>,
}

/// A GSM cell.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GsmCell {
    /// Connection status.
    pub connection_status: Option<ConnectionStatus>,
    /// Android subscription id (multi-SIM).
    pub subscription_id: Option<i32>,
    /// Band information.
    #[serde(rename = "bandGSM")]
    pub band: Band,
    /// PLMN.
    pub network: Network,
    /// Signal measurements.
    #[serde(rename = "signalGSM")]
    pub signal: GsmSignal,
    /// Cell id (16 bits).
    pub cid: Option<i32>,
    /// Location area code.
    pub lac: Option<i32>,
    /// Base station identity code (0-63).
    pub bsic: Option<i32>,
    /// Network colour code (`bsic >> 3`).
    pub ncc: Option<i32>,
    /// Base station colour code (`bsic & 7`).
    pub bcc: Option<i32>,
    /// ARFCN.
    pub arfcn: Option<i32>,
    /// Cell Global Identity: `MCC-MNC-LAC-CID`.
    pub cgi: Option<String>,
}

// -------------------------------------------------------------- WCDMA (3G)

/// WCDMA signal measurements.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WcdmaSignal {
    /// Bit error rate.
    pub bit_error_rate: Option<i32>,
    /// Signal strength in dBm.
    pub dbm: Option<i32>,
    /// Ec/Io in dB.
    pub ecio: Option<f64>,
    /// Ec/No in dB.
    pub ecno: Option<f64>,
    /// RSCP in dBm.
    pub rscp: Option<i32>,
    /// RSCP as ASU.
    pub rscp_asu: Option<i32>,
    /// RSSI in dBm.
    pub rssi: Option<i32>,
    /// RSSI as ASU.
    pub rssi_asu: Option<i32>,
}

/// A WCDMA / UMTS / HSPA cell.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WcdmaCell {
    /// Connection status.
    pub connection_status: Option<ConnectionStatus>,
    /// Android subscription id (multi-SIM).
    pub subscription_id: Option<i32>,
    /// Band information.
    #[serde(rename = "bandWCDMA")]
    pub band: Band,
    /// PLMN.
    pub network: Network,
    /// Signal measurements.
    #[serde(rename = "signalWCDMA")]
    pub signal: WcdmaSignal,
    /// UTRAN cell identity (28 bits: RNC id + short cid).
    pub ci: Option<i64>,
    /// Short cell id (16 bits).
    pub cid: Option<i32>,
    /// Radio network controller id (`ci >> 16`).
    pub rnc: Option<i32>,
    /// Location area code.
    pub lac: Option<i32>,
    /// Primary scrambling code (0-511).
    pub psc: Option<i32>,
    /// Cell Global Identity: `MCC-MNC-LAC-CI`.
    pub cgi: Option<String>,
}

// ---------------------------------------------------------------- LTE (4G)

/// LTE signal measurements.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LteSignal {
    /// Channel quality indicator (0-15).
    pub cqi: Option<i32>,
    /// RSRP as ASU.
    pub rsrp_asu: Option<i32>,
    /// RSSI as ASU.
    pub rssi_asu: Option<i32>,
    /// SINR (RSSNR) in dB.
    pub snr: Option<f64>,
    /// Timing advance.
    pub timing_advance: Option<i32>,
    /// Signal strength in dBm (the platform's main metric, RSRP on LTE).
    pub dbm: Option<i32>,
    /// RSSI in dBm (Android 10+).
    pub rssi: Option<i32>,
    /// RSRP in dBm.
    pub rsrp: Option<f64>,
    /// RSRQ in dB.
    pub rsrq: Option<f64>,
}

/// An LTE / LTE-A cell.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LteCell {
    /// Connection status.
    pub connection_status: Option<ConnectionStatus>,
    /// Android subscription id (multi-SIM).
    pub subscription_id: Option<i32>,
    /// Band information.
    #[serde(rename = "bandLTE")]
    pub band: Band,
    /// PLMN.
    pub network: Network,
    /// Signal measurements.
    #[serde(rename = "signalLTE")]
    pub signal: LteSignal,
    /// Cell bandwidth in kHz (Android 9+).
    pub bandwidth: Option<i32>,
    /// E-UTRAN cell identity (28 bits).
    pub eci: Option<i64>,
    /// Local cell id (`eci & 0xFF`).
    pub cid: Option<i32>,
    /// eNodeB id (`eci >> 8`).
    pub enb: Option<i32>,
    /// Tracking area code.
    pub tac: Option<i32>,
    /// Physical cell id (0-503).
    pub pci: Option<i32>,
    /// E-UTRAN Cell Global Identifier: `MCCMNC-ECI`.
    pub ecgi: Option<String>,
}

// ------------------------------------------------------------------ NR (5G)

/// NR signal measurements.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NrSignal {
    /// CSI-RSRP in dBm.
    pub csi_rsrp: Option<i32>,
    /// CSI-RSRP as ASU.
    pub csi_rsrp_asu: Option<i32>,
    /// CSI-RSRQ in dB.
    pub csi_rsrq: Option<i32>,
    /// CSI-SINR in dB.
    pub csi_sinr: Option<i32>,
    /// Signal strength in dBm.
    pub dbm: Option<i32>,
    /// SS-RSRP in dBm.
    pub ss_rsrp: Option<i32>,
    /// SS-RSRP as ASU.
    pub ss_rsrp_asu: Option<i32>,
    /// SS-RSRQ in dB.
    pub ss_rsrq: Option<i32>,
    /// SS-SINR in dB.
    pub ss_sinr: Option<i32>,
}

/// A 5G New Radio cell.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NrCell {
    /// Connection status (`SECONDARY` for the NR leg of an NSA connection).
    pub connection_status: Option<ConnectionStatus>,
    /// Android subscription id (multi-SIM).
    pub subscription_id: Option<i32>,
    /// Band information.
    #[serde(rename = "bandNR")]
    pub band: Band,
    /// PLMN.
    pub network: Network,
    /// Signal measurements.
    #[serde(rename = "signalNR")]
    pub signal: NrSignal,
    /// NR cell identity (36 bits).
    pub nci: Option<i64>,
    /// Physical cell id (0-1007).
    pub pci: Option<i32>,
    /// Tracking area code.
    pub tac: Option<i32>,
}

// -------------------------------------------------------------------- CDMA

/// CDMA / EV-DO signal measurements.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CdmaSignal {
    /// CDMA Ec/Io in dB.
    pub cdma_ecio: Option<f64>,
    /// CDMA RSSI in dBm.
    pub cdma_rssi: Option<i32>,
    /// Signal strength in dBm.
    pub dbm: Option<i32>,
    /// EV-DO Ec/Io in dB.
    pub evdo_ecio: Option<f64>,
    /// EV-DO RSSI in dBm.
    pub evdo_rssi: Option<i32>,
    /// EV-DO SNR (0-8).
    pub evdo_snr: Option<i32>,
}

/// A CDMA cell.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CdmaCell {
    /// Connection status.
    pub connection_status: Option<ConnectionStatus>,
    /// Android subscription id (multi-SIM).
    pub subscription_id: Option<i32>,
    /// Band information.
    #[serde(rename = "bandCDMA")]
    pub band: Band,
    /// PLMN (usually empty on CDMA).
    pub network: Network,
    /// Signal measurements.
    #[serde(rename = "signalCDMA")]
    pub signal: CdmaSignal,
    /// System id.
    pub sid: Option<i32>,
    /// Network id.
    pub nid: Option<i32>,
    /// Base station id.
    pub bid: Option<i32>,
    /// Base station latitude in decimal degrees.
    pub latitude: Option<f64>,
    /// Base station longitude in decimal degrees.
    pub longitude: Option<f64>,
}

// ----------------------------------------------------------------- TD-SCDMA

/// TD-SCDMA signal measurements.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TdscdmaSignal {
    /// Bit error rate.
    pub bit_error_rate: Option<i32>,
    /// Signal strength in dBm.
    pub dbm: Option<i32>,
    /// RSCP in dBm.
    pub rscp: Option<i32>,
    /// RSCP as ASU.
    pub rscp_asu: Option<i32>,
    /// RSSI in dBm.
    pub rssi: Option<i32>,
    /// RSSI as ASU.
    pub rssi_asu: Option<i32>,
}

/// A TD-SCDMA cell.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TdscdmaCell {
    /// Connection status.
    pub connection_status: Option<ConnectionStatus>,
    /// Android subscription id (multi-SIM).
    pub subscription_id: Option<i32>,
    /// Band information.
    #[serde(rename = "bandTDSCDMA")]
    pub band: Band,
    /// PLMN.
    pub network: Network,
    /// Signal measurements.
    #[serde(rename = "signalTDSCDMA")]
    pub signal: TdscdmaSignal,
    /// Location area code.
    pub lac: Option<i32>,
    /// Cell id.
    pub cid: Option<i32>,
    /// Cell parameters id.
    pub cpid: Option<i32>,
}
