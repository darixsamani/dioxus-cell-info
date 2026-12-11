//! [`CellData`]: the flat, one-row-per-cell record (handy for CSV and databases).

use super::cell_type::CellType;
use serde::{Deserialize, Serialize};

/// Flat view of a cell: every field of every technology side by side, `None`
/// when it does not apply. Same key names as the Flutter plugin's `CellData`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
#[allow(missing_docs)]
pub struct CellData {
    /// Unix time in milliseconds.
    pub timestamp: i64,
    /// `"GSM"`, `"WCDMA"`, `"LTE"`, `"NR"`, `"CDMA"`, `"TDSCDMA"`.
    pub r#type: String,
    pub subscription_id: Option<i32>,
    pub connection_status: Option<String>,
    pub mcc: Option<String>,
    pub mnc: Option<String>,
    pub iso: Option<String>,
    // CDMA
    pub sid: Option<i32>,
    pub nid: Option<i32>,
    pub bid: Option<i32>,
    /// Device latitude, filled when a GPS fix is available.
    pub latitude: Option<f64>,
    /// Device longitude, filled when a GPS fix is available.
    pub longitude: Option<f64>,
    // Band
    pub band_channel_number: Option<i64>,
    pub band_number: Option<i32>,
    pub band_name: Option<String>,
    pub band_downlink_frequency: Option<f64>,
    // CDMA signal
    pub cdma_rssi: Option<i32>,
    pub evdo_rssi: Option<i32>,
    pub evdo_snr: Option<i32>,
    pub cdma_ecio: Option<f64>,
    pub evdo_ecio: Option<f64>,
    // Identity
    pub cid: Option<i32>,
    pub lac: Option<i32>,
    pub bsic: Option<i32>,
    pub ncc: Option<i32>,
    pub bcc: Option<i32>,
    pub cgi: Option<String>,
    pub ci: Option<i64>,
    pub cpid: Option<i32>,
    pub rnc: Option<i32>,
    pub psc: Option<i32>,
    pub arfcn: Option<i64>,
    pub eci: Option<i64>,
    pub tac: Option<i32>,
    pub pci: Option<i32>,
    pub enb: Option<i32>,
    pub ecgi: Option<String>,
    pub nci: Option<i64>,
    pub bandwidth: Option<i32>,
    // Generic signal
    pub dbm: Option<i32>,
    pub rssi: Option<i32>,
    pub rssi_asu: Option<i32>,
    pub bit_error_rate: Option<i32>,
    pub timing_advance: Option<i32>,
    // LTE signal
    pub rsrp: Option<f64>,
    pub rsrq: Option<f64>,
    pub snr: Option<f64>,
    pub cqi: Option<i32>,
    pub rsrp_asu: Option<i32>,
    // NR signal
    pub csi_rsrp: Option<i32>,
    pub csi_rsrq: Option<i32>,
    pub csi_sinr: Option<i32>,
    pub ss_rsrp: Option<i32>,
    pub ss_rsrq: Option<i32>,
    pub ss_sinr: Option<i32>,
    pub csi_rsrp_asu: Option<i32>,
    pub ss_rsrp_asu: Option<i32>,
    // WCDMA / TD-SCDMA signal
    pub rscp: Option<i32>,
    pub rscp_asu: Option<i32>,
    pub ecno: Option<f64>,
    pub ecio: Option<f64>,
}

impl CellData {
    /// Flattens `cell` into a record stamped `timestamp` (Unix ms).
    pub fn from_cell(cell: &CellType, timestamp: i64) -> Self {
        let mut d = CellData {
            timestamp,
            r#type: cell.kind().as_type().to_string(),
            subscription_id: cell.subscription_id(),
            connection_status: cell
                .connection_status()
                .and_then(|s| serde_json::to_value(s).ok())
                .and_then(|v| v.as_str().map(str::to_owned)),
            ..Default::default()
        };
        if let Some(n) = cell.network() {
            d.mcc = n.mcc.clone();
            d.mnc = n.mnc.clone();
            d.iso = n.iso.clone();
        }
        if let Some(b) = cell.band() {
            d.band_channel_number = b.channel_number;
            d.band_number = b.number;
            d.band_name = b.name.clone();
            d.band_downlink_frequency = b.downlink_frequency;
        }
        if let Some(c) = &cell.lte {
            let s = &c.signal;
            d.cid = c.cid;
            d.eci = c.eci;
            d.tac = c.tac;
            d.pci = c.pci;
            d.enb = c.enb;
            d.ecgi = c.ecgi.clone();
            d.bandwidth = c.bandwidth;
            d.dbm = s.dbm;
            d.rssi = s.rssi;
            d.rssi_asu = s.rssi_asu;
            d.rsrp = s.rsrp;
            d.rsrq = s.rsrq;
            d.snr = s.snr;
            d.cqi = s.cqi;
            d.rsrp_asu = s.rsrp_asu;
            d.timing_advance = s.timing_advance;
        }
        if let Some(c) = &cell.nr {
            let s = &c.signal;
            d.nci = c.nci;
            d.pci = c.pci;
            d.tac = c.tac;
            d.dbm = s.dbm;
            d.csi_rsrp = s.csi_rsrp;
            d.csi_rsrq = s.csi_rsrq;
            d.csi_sinr = s.csi_sinr;
            d.ss_rsrp = s.ss_rsrp;
            d.ss_rsrq = s.ss_rsrq;
            d.ss_sinr = s.ss_sinr;
            d.csi_rsrp_asu = s.csi_rsrp_asu;
            d.ss_rsrp_asu = s.ss_rsrp_asu;
        }
        if let Some(c) = &cell.wcdma {
            let s = &c.signal;
            d.ci = c.ci;
            d.cid = c.cid;
            d.rnc = c.rnc;
            d.lac = c.lac;
            d.psc = c.psc;
            d.cgi = c.cgi.clone();
            d.dbm = s.dbm;
            d.rssi = s.rssi;
            d.rssi_asu = s.rssi_asu;
            d.rscp = s.rscp;
            d.rscp_asu = s.rscp_asu;
            d.ecno = s.ecno;
            d.ecio = s.ecio;
            d.bit_error_rate = s.bit_error_rate;
        }
        if let Some(c) = &cell.gsm {
            let s = &c.signal;
            d.cid = c.cid;
            d.lac = c.lac;
            d.bsic = c.bsic;
            d.ncc = c.ncc;
            d.bcc = c.bcc;
            d.cgi = c.cgi.clone();
            d.arfcn = c.arfcn.map(i64::from).or(c.band.channel_number);
            d.dbm = s.dbm;
            d.rssi = s.rssi;
            d.rssi_asu = s.rssi_asu;
            d.bit_error_rate = s.bit_error_rate;
            d.timing_advance = s.timing_advance;
        }
        if let Some(c) = &cell.tdscdma {
            let s = &c.signal;
            d.cid = c.cid;
            d.lac = c.lac;
            d.cpid = c.cpid;
            d.dbm = s.dbm;
            d.rssi = s.rssi;
            d.rssi_asu = s.rssi_asu;
            d.rscp = s.rscp;
            d.rscp_asu = s.rscp_asu;
            d.bit_error_rate = s.bit_error_rate;
        }
        if let Some(c) = &cell.cdma {
            let s = &c.signal;
            d.sid = c.sid;
            d.nid = c.nid;
            d.bid = c.bid;
            d.dbm = s.dbm;
            d.cdma_rssi = s.cdma_rssi;
            d.cdma_ecio = s.cdma_ecio;
            d.evdo_rssi = s.evdo_rssi;
            d.evdo_ecio = s.evdo_ecio;
            d.evdo_snr = s.evdo_snr;
        }
        d
    }
}
