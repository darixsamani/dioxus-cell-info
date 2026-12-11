//! [`CellType`]: one cell of any technology, mirroring `CellType` of the Flutter plugin.

use super::cells::*;
use super::common::{Band, CellKind, ConnectionStatus, Generation, Network};
use crate::bands;
use crate::quality::SignalQuality;
use serde::{Deserialize, Serialize};

/// A named measurement, ready to display.
#[derive(Debug, Clone, PartialEq)]
pub struct Metric {
    /// Short name (`"RSRP"`, `"SS-SINR"`...).
    pub name: &'static str,
    /// Value.
    pub value: f64,
    /// Unit (`"dBm"`, `"dB"`, `""`).
    pub unit: &'static str,
}

impl Metric {
    fn new(name: &'static str, value: f64, unit: &'static str) -> Self {
        Self { name, value, unit }
    }
}

/// A cell. Exactly one of the technology fields is set; `type` tells which.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CellType {
    /// `"GSM"`, `"WCDMA"`, `"LTE"`, `"NR"`, `"CDMA"` or `"TDSCDMA"`.
    pub r#type: String,
    /// GSM cell.
    pub gsm: Option<GsmCell>,
    /// WCDMA cell.
    pub wcdma: Option<WcdmaCell>,
    /// LTE cell.
    pub lte: Option<LteCell>,
    /// NR cell.
    pub nr: Option<NrCell>,
    /// CDMA cell.
    pub cdma: Option<CdmaCell>,
    /// TD-SCDMA cell.
    pub tdscdma: Option<TdscdmaCell>,
}

macro_rules! ctor {
    ($(#[$m:meta])* $fn:ident, $field:ident, $ty:ty, $tag:literal) => {
        $(#[$m])*
        pub fn $fn(cell: $ty) -> Self {
            Self { r#type: $tag.to_string(), $field: Some(cell), ..Default::default() }
        }
    };
}

impl CellType {
    ctor!(
        /// Wraps a GSM cell.
        from_gsm,
        gsm,
        GsmCell,
        "GSM"
    );
    ctor!(
        /// Wraps a WCDMA cell.
        from_wcdma,
        wcdma,
        WcdmaCell,
        "WCDMA"
    );
    ctor!(
        /// Wraps an LTE cell.
        from_lte,
        lte,
        LteCell,
        "LTE"
    );
    ctor!(
        /// Wraps an NR cell.
        from_nr,
        nr,
        NrCell,
        "NR"
    );
    ctor!(
        /// Wraps a CDMA cell.
        from_cdma,
        cdma,
        CdmaCell,
        "CDMA"
    );
    ctor!(
        /// Wraps a TD-SCDMA cell.
        from_tdscdma,
        tdscdma,
        TdscdmaCell,
        "TDSCDMA"
    );

    /// Radio technology (from the populated field, falling back to `type`).
    pub fn kind(&self) -> CellKind {
        if self.lte.is_some() {
            CellKind::Lte
        } else if self.nr.is_some() {
            CellKind::Nr
        } else if self.wcdma.is_some() {
            CellKind::Wcdma
        } else if self.gsm.is_some() {
            CellKind::Gsm
        } else if self.tdscdma.is_some() {
            CellKind::Tdscdma
        } else if self.cdma.is_some() {
            CellKind::Cdma
        } else {
            CellKind::from_type(&self.r#type)
        }
    }

    /// 2G / 3G / 4G / 5G.
    pub fn generation(&self) -> Option<Generation> {
        self.kind().generation()
    }

    /// PLMN of the cell.
    pub fn network(&self) -> Option<&Network> {
        Some(match self.kind() {
            CellKind::Lte => &self.lte.as_ref()?.network,
            CellKind::Nr => &self.nr.as_ref()?.network,
            CellKind::Wcdma => &self.wcdma.as_ref()?.network,
            CellKind::Gsm => &self.gsm.as_ref()?.network,
            CellKind::Tdscdma => &self.tdscdma.as_ref()?.network,
            CellKind::Cdma => &self.cdma.as_ref()?.network,
            CellKind::Unknown => return None,
        })
    }

    /// Band of the cell.
    pub fn band(&self) -> Option<&Band> {
        Some(match self.kind() {
            CellKind::Lte => &self.lte.as_ref()?.band,
            CellKind::Nr => &self.nr.as_ref()?.band,
            CellKind::Wcdma => &self.wcdma.as_ref()?.band,
            CellKind::Gsm => &self.gsm.as_ref()?.band,
            CellKind::Tdscdma => &self.tdscdma.as_ref()?.band,
            CellKind::Cdma => &self.cdma.as_ref()?.band,
            CellKind::Unknown => return None,
        })
    }

    fn band_mut(&mut self) -> Option<&mut Band> {
        if let Some(c) = self.lte.as_mut() {
            Some(&mut c.band)
        } else if let Some(c) = self.nr.as_mut() {
            Some(&mut c.band)
        } else if let Some(c) = self.wcdma.as_mut() {
            Some(&mut c.band)
        } else if let Some(c) = self.gsm.as_mut() {
            Some(&mut c.band)
        } else if let Some(c) = self.tdscdma.as_mut() {
            Some(&mut c.band)
        } else {
            self.cdma.as_mut().map(|c| &mut c.band)
        }
    }

    /// Connection status.
    pub fn connection_status(&self) -> Option<ConnectionStatus> {
        match self.kind() {
            CellKind::Lte => self.lte.as_ref()?.connection_status,
            CellKind::Nr => self.nr.as_ref()?.connection_status,
            CellKind::Wcdma => self.wcdma.as_ref()?.connection_status,
            CellKind::Gsm => self.gsm.as_ref()?.connection_status,
            CellKind::Tdscdma => self.tdscdma.as_ref()?.connection_status,
            CellKind::Cdma => self.cdma.as_ref()?.connection_status,
            CellKind::Unknown => None,
        }
    }

    /// Android subscription id (which SIM sees this cell).
    pub fn subscription_id(&self) -> Option<i32> {
        match self.kind() {
            CellKind::Lte => self.lte.as_ref()?.subscription_id,
            CellKind::Nr => self.nr.as_ref()?.subscription_id,
            CellKind::Wcdma => self.wcdma.as_ref()?.subscription_id,
            CellKind::Gsm => self.gsm.as_ref()?.subscription_id,
            CellKind::Tdscdma => self.tdscdma.as_ref()?.subscription_id,
            CellKind::Cdma => self.cdma.as_ref()?.subscription_id,
            CellKind::Unknown => None,
        }
    }

    /// Channel number (EARFCN / NR-ARFCN / UARFCN / ARFCN).
    pub fn channel(&self) -> Option<i64> {
        self.band()?.channel_number
    }

    /// Full cell identity: ECI (LTE), NCI (NR), CI (WCDMA), CID (GSM / TD-SCDMA), BID (CDMA).
    pub fn cell_id(&self) -> Option<i64> {
        match self.kind() {
            CellKind::Lte => self.lte.as_ref()?.eci,
            CellKind::Nr => self.nr.as_ref()?.nci,
            CellKind::Wcdma => self.wcdma.as_ref()?.ci,
            CellKind::Gsm => self.gsm.as_ref()?.cid.map(i64::from),
            CellKind::Tdscdma => self.tdscdma.as_ref()?.cid.map(i64::from),
            CellKind::Cdma => self.cdma.as_ref()?.bid.map(i64::from),
            CellKind::Unknown => None,
        }
    }

    /// Tracking area code (LTE / NR) or location area code (2G / 3G).
    pub fn area_code(&self) -> Option<i32> {
        match self.kind() {
            CellKind::Lte => self.lte.as_ref()?.tac,
            CellKind::Nr => self.nr.as_ref()?.tac,
            CellKind::Wcdma => self.wcdma.as_ref()?.lac,
            CellKind::Gsm => self.gsm.as_ref()?.lac,
            CellKind::Tdscdma => self.tdscdma.as_ref()?.lac,
            CellKind::Cdma | CellKind::Unknown => None,
        }
    }

    /// Physical identity: PCI (LTE / NR), PSC (WCDMA), BSIC (GSM), CPID (TD-SCDMA).
    pub fn physical_id(&self) -> Option<i32> {
        match self.kind() {
            CellKind::Lte => self.lte.as_ref()?.pci,
            CellKind::Nr => self.nr.as_ref()?.pci,
            CellKind::Wcdma => self.wcdma.as_ref()?.psc,
            CellKind::Gsm => self.gsm.as_ref()?.bsic,
            CellKind::Tdscdma => self.tdscdma.as_ref()?.cpid,
            CellKind::Cdma | CellKind::Unknown => None,
        }
    }

    /// Name of [`physical_id`](Self::physical_id) for this technology.
    pub fn physical_id_name(&self) -> &'static str {
        match self.kind() {
            CellKind::Lte | CellKind::Nr => "PCI",
            CellKind::Wcdma => "PSC",
            CellKind::Gsm => "BSIC",
            CellKind::Tdscdma => "CPID",
            _ => "ID",
        }
    }

    /// Every available measurement of the cell, the most representative first.
    pub fn metrics(&self) -> Vec<Metric> {
        let mut out = Vec::new();
        let mut push = |name: &'static str, value: Option<f64>, unit: &'static str| {
            if let Some(v) = value {
                out.push(Metric::new(name, v, unit));
            }
        };
        let i = |v: Option<i32>| v.map(f64::from);
        if let Some(c) = &self.lte {
            let s = &c.signal;
            push("RSRP", s.rsrp.or(i(s.dbm)), "dBm");
            push("RSRQ", s.rsrq, "dB");
            push("SINR", s.snr, "dB");
            push("RSSI", i(s.rssi), "dBm");
            push("CQI", i(s.cqi), "");
            push("TA", i(s.timing_advance), "");
        } else if let Some(c) = &self.nr {
            let s = &c.signal;
            push("SS-RSRP", i(s.ss_rsrp).or(i(s.dbm)), "dBm");
            push("SS-RSRQ", i(s.ss_rsrq), "dB");
            push("SS-SINR", i(s.ss_sinr), "dB");
            push("CSI-RSRP", i(s.csi_rsrp), "dBm");
            push("CSI-RSRQ", i(s.csi_rsrq), "dB");
            push("CSI-SINR", i(s.csi_sinr), "dB");
        } else if let Some(c) = &self.wcdma {
            let s = &c.signal;
            push("RSCP", i(s.rscp).or(i(s.dbm)), "dBm");
            push("Ec/No", s.ecno.or(s.ecio), "dB");
            push("RSSI", i(s.rssi), "dBm");
            push("BER", i(s.bit_error_rate), "");
        } else if let Some(c) = &self.gsm {
            let s = &c.signal;
            push("RSSI", i(s.rssi).or(i(s.dbm)), "dBm");
            push("BER", i(s.bit_error_rate), "");
            push("TA", i(s.timing_advance), "");
        } else if let Some(c) = &self.tdscdma {
            let s = &c.signal;
            push("RSCP", i(s.rscp).or(i(s.dbm)), "dBm");
            push("RSSI", i(s.rssi), "dBm");
            push("BER", i(s.bit_error_rate), "");
        } else if let Some(c) = &self.cdma {
            let s = &c.signal;
            push("RSSI", i(s.cdma_rssi).or(i(s.dbm)), "dBm");
            push("Ec/Io", s.cdma_ecio, "dB");
            push("EV-DO RSSI", i(s.evdo_rssi), "dBm");
            push("EV-DO SNR", i(s.evdo_snr), "");
        }
        out
    }

    /// The most representative measurement (RSRP on LTE, SS-RSRP on NR...).
    pub fn primary_metric(&self) -> Option<Metric> {
        self.metrics().into_iter().next()
    }

    /// Main signal power in dBm.
    pub fn signal_dbm(&self) -> Option<f64> {
        self.primary_metric()
            .filter(|m| m.unit == "dBm")
            .map(|m| m.value)
    }

    /// Quality bucket computed from the main power measurement.
    pub fn quality(&self) -> Option<SignalQuality> {
        let dbm = self.signal_dbm()?;
        let thresholds = match self.kind() {
            CellKind::Lte | CellKind::Nr => [-80.0, -90.0, -100.0, -110.0],
            CellKind::Wcdma | CellKind::Tdscdma => [-70.0, -85.0, -100.0, -110.0],
            CellKind::Gsm | CellKind::Cdma => [-70.0, -85.0, -100.0, -110.0],
            CellKind::Unknown => return None,
        };
        Some(SignalQuality::from_dbm(dbm, thresholds))
    }

    /// Fills the band (number, name, frequency) from the channel number and
    /// derives the identifiers that follow from others (eNB, RNC, NCC/BCC,
    /// CGI/ECGI...). Existing values are never overwritten.
    pub fn resolve(&mut self) {
        let kind = self.kind();
        let mcc = self.network().and_then(|n| n.mcc.clone());
        if let Some(band) = self.band_mut() {
            if let Some(channel) = band.channel_number {
                if band.number.is_none() || band.downlink_frequency.is_none() {
                    let found = match kind {
                        CellKind::Lte => bands::lte_band(channel),
                        CellKind::Nr => bands::nr_band(channel),
                        CellKind::Wcdma => bands::umts_band(channel),
                        CellKind::Gsm => bands::gsm_band(channel, mcc.as_deref()),
                        _ => None,
                    };
                    if let Some(found) = found {
                        band.number.get_or_insert(found.number);
                        band.name.get_or_insert(found.name);
                        band.downlink_frequency = band.downlink_frequency.or(found.frequency);
                    }
                }
            }
        }
        if let Some(c) = self.lte.as_mut() {
            if let Some(eci) = c.eci {
                c.enb.get_or_insert((eci >> 8) as i32);
                c.cid.get_or_insert((eci & 0xFF) as i32);
                if c.ecgi.is_none() {
                    c.ecgi = c.network.plmn().map(|p| format!("{p}-{eci}"));
                }
            }
        }
        if let Some(c) = self.wcdma.as_mut() {
            if let Some(ci) = c.ci {
                c.rnc.get_or_insert((ci >> 16) as i32);
                c.cid.get_or_insert((ci & 0xFFFF) as i32);
            }
            if c.cgi.is_none() {
                if let (Some(m), Some(n), Some(l), Some(ci)) =
                    (&c.network.mcc, &c.network.mnc, c.lac, c.ci)
                {
                    c.cgi = Some(format!("{m}-{n}-{l}-{ci}"));
                }
            }
        }
        if let Some(c) = self.gsm.as_mut() {
            if let Some(bsic) = c.bsic {
                c.ncc.get_or_insert(bsic >> 3);
                c.bcc.get_or_insert(bsic & 7);
            }
            if c.cgi.is_none() {
                if let (Some(m), Some(n), Some(l), Some(ci)) =
                    (&c.network.mcc, &c.network.mnc, c.lac, c.cid)
                {
                    c.cgi = Some(format!("{m}-{n}-{l}-{ci}"));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lte(eci: i64, earfcn: i64, rsrp: f64) -> CellType {
        let mut c = CellType::from_lte(LteCell {
            eci: Some(eci),
            band: Band {
                channel_number: Some(earfcn),
                ..Default::default()
            },
            network: Network {
                mcc: Some("624".into()),
                mnc: Some("01".into()),
                ..Default::default()
            },
            signal: LteSignal {
                rsrp: Some(rsrp),
                ..Default::default()
            },
            ..Default::default()
        });
        c.resolve();
        c
    }

    #[test]
    fn resolve_fills_derived_fields() {
        let c = lte(0x0102_0304, 1300, -95.0);
        let l = c.lte.as_ref().unwrap();
        assert_eq!(l.enb, Some(0x010203));
        assert_eq!(l.cid, Some(4));
        assert_eq!(l.band.number, Some(3));
        assert_eq!(l.ecgi.as_deref(), Some("62401-16909060"));
        assert_eq!(c.generation(), Some(Generation::G4));
        assert_eq!(c.quality(), Some(SignalQuality::Fair));
        assert_eq!(c.primary_metric().unwrap().name, "RSRP");
    }

    #[test]
    fn json_roundtrip_uses_flutter_keys() {
        let c = lte(1, 1300, -90.0);
        let json = serde_json::to_string(&c).unwrap();
        assert!(json.contains("\"bandLTE\"") && json.contains("\"signalLTE\""));
        assert!(json.contains("\"type\":\"LTE\""));
        let back: CellType = serde_json::from_str(&json).unwrap();
        assert_eq!(back, c);
    }
}
