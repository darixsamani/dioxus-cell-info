//! Simulated backend (feature `mock`): lets you develop the UI on a desktop.
//!
//! The scenario changes every 20 s and walks through every technology
//! (LTE -> 5G NSA -> 3G -> 2G -> LTE on another operator), along a looping
//! route. Everything here is **made up**, including operator names and cell ids.

use super::{Backend, Platform};
use crate::error::{Error, Result};
use crate::models::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::Instant;

static START: OnceLock<Instant> = OnceLock::new();
const SCENARIO_SECONDS: f64 = 20.0;

pub(crate) struct MockBackend {
    location_on: AtomicBool,
}

impl MockBackend {
    pub(crate) fn new() -> Self {
        START.get_or_init(Instant::now);
        Self {
            location_on: AtomicBool::new(false),
        }
    }

    fn t(&self) -> f64 {
        START.get_or_init(Instant::now).elapsed().as_secs_f64()
    }
}

/// Smooth pseudo-noise in [-1, 1], deterministic in `t`.
fn wobble(t: f64, seed: f64) -> f64 {
    ((t / 4.0 + seed).sin() * 0.6 + (t * 1.7 + seed * 3.0).sin() * 0.4).clamp(-1.0, 1.0)
}

fn network(mnc: &str) -> Network {
    Network {
        iso: Some("cm".into()),
        mcc: Some("624".into()),
        mnc: Some(mnc.into()),
    }
}

fn band(channel: i64) -> Band {
    Band {
        channel_number: Some(channel),
        ..Default::default()
    }
}

fn lte(
    t: f64,
    mnc: &str,
    earfcn: i64,
    eci: i64,
    pci: i32,
    base: f64,
    status: ConnectionStatus,
) -> CellType {
    let rsrp = base + 5.0 * wobble(t, pci as f64);
    CellType::from_lte(LteCell {
        connection_status: Some(status),
        subscription_id: Some(1),
        band: band(earfcn),
        network: network(mnc),
        signal: LteSignal {
            rsrp: Some(rsrp.round()),
            dbm: Some(rsrp.round() as i32),
            rsrq: Some((-11.0 + 3.0 * wobble(t, 1.0 + pci as f64)).round()),
            snr: Some((14.0 + 6.0 * wobble(t, 2.0 + pci as f64) * 10.0).round() / 10.0),
            rssi: Some((rsrp + 25.0).round() as i32),
            cqi: Some(9 + (3.0 * wobble(t, 4.0)).round() as i32),
            timing_advance: Some(4),
            ..Default::default()
        },
        bandwidth: Some(10_000),
        eci: Some(eci),
        tac: Some(4120),
        pci: Some(pci),
        ..Default::default()
    })
}

fn nr(t: f64, nrarfcn: i64, nci: i64, pci: i32, base: f64) -> CellType {
    let ss = base + 6.0 * wobble(t, 9.0);
    CellType::from_nr(NrCell {
        connection_status: Some(ConnectionStatus::Secondary),
        subscription_id: Some(1),
        band: band(nrarfcn),
        network: network("01"),
        signal: NrSignal {
            ss_rsrp: Some(ss.round() as i32),
            ss_rsrq: Some(-12),
            ss_sinr: Some((12.0 + 8.0 * wobble(t, 5.0)).round() as i32),
            csi_rsrp: Some((ss + 1.0).round() as i32),
            dbm: Some(ss.round() as i32),
            ..Default::default()
        },
        nci: Some(nci),
        pci: Some(pci),
        tac: Some(4120),
        ..Default::default()
    })
}

fn wcdma(t: f64, uarfcn: i64, ci: i64, psc: i32, base: f64, status: ConnectionStatus) -> CellType {
    let rscp = base + 4.0 * wobble(t, psc as f64);
    CellType::from_wcdma(WcdmaCell {
        connection_status: Some(status),
        subscription_id: Some(1),
        band: band(uarfcn),
        network: network("01"),
        signal: WcdmaSignal {
            rscp: Some(rscp.round() as i32),
            dbm: Some(rscp.round() as i32),
            ecno: Some((-9.0 + 2.0 * wobble(t, 3.0)).round()),
            ..Default::default()
        },
        ci: Some(ci),
        lac: Some(2071),
        psc: Some(psc),
        ..Default::default()
    })
}

fn gsm(t: f64, arfcn: i64, cid: i32, bsic: i32, base: f64, status: ConnectionStatus) -> CellType {
    let dbm = base + 3.0 * wobble(t, cid as f64);
    CellType::from_gsm(GsmCell {
        connection_status: Some(status),
        subscription_id: Some(1),
        band: band(arfcn),
        network: network("01"),
        signal: GsmSignal {
            rssi: Some(dbm.round() as i32),
            dbm: Some(dbm.round() as i32),
            bit_error_rate: Some(0),
            timing_advance: Some(1),
            ..Default::default()
        },
        cid: Some(cid),
        lac: Some(2071),
        bsic: Some(bsic),
        arfcn: Some(arfcn as i32),
        ..Default::default()
    })
}

fn scenario(t: f64) -> CellsResponse {
    use ConnectionStatus::{None as Nb, Primary, Secondary};
    let _ = Secondary;
    let idx = ((t / SCENARIO_SECONDS) as u64 % 5) as usize;
    let mut r = CellsResponse {
        timestamp: now_ms(),
        ..Default::default()
    };
    match idx {
        0 => {
            r.primary_cell_list
                .push(lte(t, "01", 1300, 0x0A1B_2C01, 101, -84.0, Primary));
            r.neighboring_cell_list
                .push(lte(t, "01", 1300, 0x0A1B_2C02, 102, -97.0, Nb));
            r.neighboring_cell_list
                .push(lte(t, "01", 6300, 0x0A1B_3003, 215, -103.0, Nb));
            r.neighboring_cell_list
                .push(wcdma(t, 10_713, 0x0123_4567, 311, -92.0, Nb));
        }
        1 => {
            r.primary_cell_list
                .push(lte(t, "01", 1300, 0x0A1B_2C01, 101, -88.0, Primary));
            r.secondary_cell_list
                .push(nr(t, 633_334, 0x0000_0A1B_2C10, 417, -92.0));
            r.neighboring_cell_list
                .push(lte(t, "01", 1300, 0x0A1B_2C02, 102, -99.0, Nb));
        }
        2 => {
            r.primary_cell_list
                .push(wcdma(t, 10_713, 0x0123_4567, 311, -86.0, Primary));
            r.neighboring_cell_list
                .push(wcdma(t, 10_713, 0x0123_4568, 312, -97.0, Nb));
            r.neighboring_cell_list
                .push(gsm(t, 60, 4421, 21, -90.0, Nb));
        }
        3 => {
            r.primary_cell_list
                .push(gsm(t, 60, 4420, 20, -79.0, Primary));
            r.neighboring_cell_list
                .push(gsm(t, 74, 4421, 21, -91.0, Nb));
            r.neighboring_cell_list
                .push(gsm(t, 600, 5030, 33, -99.0, Nb));
        }
        _ => {
            r.primary_cell_list
                .push(lte(t, "02", 6300, 0x0B2C_3D01, 330, -97.0, Primary));
            r.neighboring_cell_list
                .push(lte(t, "02", 6300, 0x0B2C_3D02, 331, -108.0, Nb));
        }
    }
    r
}

fn sims() -> Vec<SimInfo> {
    vec![
        SimInfo {
            carrier_name: Some("Mock Operator A".into()),
            display_name: Some("SIM 1".into()),
            mcc: Some("624".into()),
            mnc: Some("01".into()),
            sim_slot_index: Some(0),
            subscription_id: Some(1),
            country_iso: Some("cm".into()),
            ..Default::default()
        },
        SimInfo {
            carrier_name: Some("Mock Operator B".into()),
            display_name: Some("SIM 2".into()),
            mcc: Some("624".into()),
            mnc: Some("02".into()),
            sim_slot_index: Some(1),
            subscription_id: Some(2),
            country_iso: Some("cm".into()),
            ..Default::default()
        },
    ]
}

impl Backend for MockBackend {
    fn platform(&self) -> Platform {
        Platform::Mock
    }

    fn check_permissions(&self) -> Result<PermissionStatus> {
        Ok(PermissionStatus {
            fine_location: true,
            coarse_location: true,
            phone_state: true,
        })
    }

    fn request_permissions(&self) -> Result<()> {
        Ok(())
    }

    fn cell_info(&self) -> Result<CellsResponse> {
        Ok(scenario(self.t()))
    }

    fn cached_cell_info(&self) -> Result<Option<CellsResponse>> {
        Ok(None)
    }

    fn sim_info(&self) -> Result<SimInfoResponse> {
        Ok(SimInfoResponse {
            sim_info_list: sims(),
        })
    }

    fn service_info(&self) -> Result<ServiceInfo> {
        let idx = ((self.t() / SCENARIO_SECONDS) as u64 % 5) as usize;
        let (name, data, nr_state, mnc) = match idx {
            0 => ("Mock Operator A", "LTE", "NONE", "01"),
            1 => ("Mock Operator A", "LTE", "CONNECTED", "01"),
            2 => ("Mock Operator A", "HSPAP", "NONE", "01"),
            3 => ("Mock Operator A", "EDGE", "NONE", "01"),
            _ => ("Mock Operator B", "LTE_CA", "NONE", "02"),
        };
        Ok(ServiceInfo {
            operator_name: Some(name.into()),
            operator_numeric: Some(format!("624{mnc}")),
            sim_operator_name: Some(name.into()),
            data_network_type: Some(data.into()),
            voice_network_type: Some(data.into()),
            is_roaming: Some(false),
            nr_state: Some(nr_state.into()),
            carrier_aggregation: Some(data == "LTE_CA"),
            cell_bandwidths: if data == "LTE_CA" {
                vec![10_000, 5_000]
            } else {
                vec![]
            },
        })
    }

    fn device_info(&self) -> Result<DeviceInfo> {
        Ok(DeviceInfo {
            manufacturer: Some("Mock".into()),
            brand: Some("Mock".into()),
            model: Some("Desktop simulator".into()),
            device: Some("mock".into()),
            release: Some("0".into()),
            sdk_int: Some(0),
            ..Default::default()
        })
    }

    fn start_location(&self, _: &LocationOptions) -> Result<()> {
        self.location_on.store(true, Ordering::Relaxed);
        Ok(())
    }

    fn stop_location(&self) -> Result<()> {
        self.location_on.store(false, Ordering::Relaxed);
        Ok(())
    }

    fn location(&self) -> Result<Option<Location>> {
        if !self.location_on.load(Ordering::Relaxed) {
            return Ok(None);
        }
        let t = self.t();
        // A lazy loop of roughly 1 km around an arbitrary starting point.
        let lat = 4.0511 + 0.0045 * (t / 90.0).sin();
        let lon = 9.7679 + 0.0060 * (t / 70.0).cos();
        Ok(Some(Location {
            latitude: lat,
            longitude: lon,
            altitude: Some(12.0),
            accuracy: Some(6.0 + 2.0 * wobble(t, 7.0).abs()),
            speed: Some(8.0 + 3.0 * wobble(t, 11.0)),
            bearing: Some((t * 4.0) % 360.0),
            provider: Some("mock".into()),
            timestamp: now_ms(),
        }))
    }

    fn export_file(&self, name: &str, contents: &str) -> Result<String> {
        let dir = std::env::temp_dir().join("dioxus-cell-info");
        std::fs::create_dir_all(&dir).map_err(|e| Error::Native(e.to_string()))?;
        let safe: String = name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || "._-".contains(c) {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let path = dir.join(safe);
        std::fs::write(&path, contents).map_err(|e| Error::Native(e.to_string()))?;
        Ok(path.display().to_string())
    }

    fn share_text(&self, _: &str, _: &str) -> Result<()> {
        Err(Error::Native(
            "sharing is not available with the mock backend".into(),
        ))
    }
}
