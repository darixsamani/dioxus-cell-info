//! Session logic, independent of the UI: statistics and CSV export.

use dioxus_cell_info::{CellType, Generation, Snapshot};

/// Min / mean / max of the main signal power for one generation.
#[derive(Debug, Clone, PartialEq)]
pub struct GenStats {
    pub generation: Generation,
    pub samples: usize,
    pub min: f64,
    pub mean: f64,
    pub max: f64,
}

/// Statistics of the *serving* cells, per generation.
pub fn stats(samples: &[Snapshot]) -> Vec<GenStats> {
    Generation::ALL
        .iter()
        .filter_map(|&g| {
            let values: Vec<f64> = samples
                .iter()
                .flat_map(|s| s.cells.serving_cells())
                .filter(|c| c.generation() == Some(g))
                .filter_map(CellType::signal_dbm)
                .collect();
            if values.is_empty() {
                return None;
            }
            let sum: f64 = values.iter().sum();
            Some(GenStats {
                generation: g,
                samples: values.len(),
                min: values.iter().cloned().fold(f64::INFINITY, f64::min),
                mean: sum / values.len() as f64,
                max: values.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
            })
        })
        .collect()
}

fn esc(value: &str) -> String {
    if value.contains([',', '"', '\n']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn o<T: ToString>(v: Option<T>) -> String {
    v.map(|v| esc(&v.to_string())).unwrap_or_default()
}

const HEADER: &str = "timestamp,operator,data_network,nr_state,latitude,longitude,speed_kmh,accuracy_m,\
generation,type,subscription_id,status,mcc,mnc,band,band_name,channel,freq_mhz,cell_id,tac_lac,pci_psc,\
rsrp,rsrq,sinr,ss_rsrp,ss_rsrq,ss_sinr,rscp,ecno,rssi,dbm,ta,cqi";

/// One CSV row per serving / secondary cell of every sample.
pub fn to_csv(samples: &[Snapshot]) -> String {
    let mut out = String::from(HEADER);
    out.push('\n');
    for s in samples {
        let operator = o(s.operator_name());
        let net = o(s.service.as_ref().and_then(|v| v.data_network_type.clone()));
        let nr_state = o(s.service.as_ref().and_then(|v| v.nr_state.clone()));
        let (lat, lon, speed, acc) = match &s.location {
            Some(l) => (
                format!("{:.6}", l.latitude),
                format!("{:.6}", l.longitude),
                l.speed_kmh().map(|v| format!("{v:.1}")).unwrap_or_default(),
                l.accuracy.map(|v| format!("{v:.1}")).unwrap_or_default(),
            ),
            None => Default::default(),
        };
        for (cell, d) in s.cells.serving_cells().zip(s.cells.cell_data_list.iter()) {
            let row = [
                s.timestamp.to_string(),
                operator.clone(),
                net.clone(),
                nr_state.clone(),
                lat.clone(),
                lon.clone(),
                speed.clone(),
                acc.clone(),
                cell.generation()
                    .map(|g| g.label().to_string())
                    .unwrap_or_default(),
                d.r#type.clone(),
                o(d.subscription_id),
                o(d.connection_status.clone()),
                o(d.mcc.clone()),
                o(d.mnc.clone()),
                o(d.band_number),
                o(d.band_name.clone()),
                o(d.band_channel_number),
                o(d.band_downlink_frequency),
                o(cell.cell_id()),
                o(cell.area_code()),
                o(cell.physical_id()),
                o(d.rsrp),
                o(d.rsrq),
                o(d.snr),
                o(d.ss_rsrp),
                o(d.ss_rsrq),
                o(d.ss_sinr),
                o(d.rscp),
                o(d.ecno),
                o(d.rssi),
                o(d.dbm),
                o(d.timing_advance),
                o(d.cqi),
            ];
            out.push_str(&row.join(","));
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus_cell_info::{CellsResponse, LteCell, LteSignal};

    fn sample(rsrp: f64) -> Snapshot {
        let mut cells = CellsResponse {
            primary_cell_list: vec![CellType::from_lte(LteCell {
                signal: LteSignal {
                    rsrp: Some(rsrp),
                    ..Default::default()
                },
                ..Default::default()
            })],
            ..Default::default()
        };
        cells.normalize(1);
        Snapshot {
            timestamp: 1,
            cells,
            ..Default::default()
        }
    }

    #[test]
    fn stats_and_csv() {
        let s = vec![sample(-80.0), sample(-100.0)];
        let st = stats(&s);
        assert_eq!(st.len(), 1);
        assert_eq!((st[0].min, st[0].mean, st[0].max), (-100.0, -90.0, -80.0));
        let csv = to_csv(&s);
        assert_eq!(csv.lines().count(), 3);
        assert_eq!(
            csv.lines().next().unwrap().split(',').count(),
            csv.lines().nth(1).unwrap().split(',').count()
        );
    }
}
