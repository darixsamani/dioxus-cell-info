//! Types shared by every radio technology.

use serde::{Deserialize, Serialize};
use std::fmt;

/// PLMN of a cell: country ISO code + MCC + MNC.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Network {
    /// Lower-case ISO 3166 country code (`"cm"`), when the platform knows it.
    pub iso: Option<String>,
    /// Mobile Country Code (`"624"`).
    pub mcc: Option<String>,
    /// Mobile Network Code, leading zeros preserved (`"01"`).
    pub mnc: Option<String>,
}

impl Network {
    /// `MCC` + `MNC` concatenated (`"62401"`), if both are known.
    pub fn plmn(&self) -> Option<String> {
        Some(format!("{}{}", self.mcc.as_deref()?, self.mnc.as_deref()?))
    }
}

/// Frequency band information of a cell.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Band {
    /// Channel number: ARFCN (GSM), UARFCN (UMTS), EARFCN (LTE) or NR-ARFCN (5G).
    pub channel_number: Option<i64>,
    /// 3GPP band number (`3` for LTE B3, `78` for NR n78, `900` for GSM 900).
    pub number: Option<i32>,
    /// Nominal band name (`"1800"`, `"3500"`...).
    pub name: Option<String>,
    /// Downlink centre frequency in MHz, computed from the channel number.
    pub downlink_frequency: Option<f64>,
}

/// How the device is attached to a cell.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConnectionStatus {
    /// Serving cell.
    Primary,
    /// Secondary serving cell (carrier aggregation, EN-DC NR leg...).
    Secondary,
    /// Visible neighbour, not connected.
    None,
    /// The platform does not say.
    #[default]
    #[serde(other)]
    Unknown,
}

/// Mobile generation, as marketed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Generation {
    /// GSM / GPRS / EDGE / CDMA 1x.
    #[serde(rename = "2G")]
    G2,
    /// UMTS / HSPA / TD-SCDMA / EV-DO.
    #[serde(rename = "3G")]
    G3,
    /// LTE / LTE-A.
    #[serde(rename = "4G")]
    G4,
    /// NR.
    #[serde(rename = "5G")]
    G5,
}

impl Generation {
    /// All generations, oldest first.
    pub const ALL: [Generation; 4] = [
        Generation::G2,
        Generation::G3,
        Generation::G4,
        Generation::G5,
    ];

    /// `"2G"`, `"3G"`, `"4G"` or `"5G"`.
    pub fn label(self) -> &'static str {
        match self {
            Generation::G2 => "2G",
            Generation::G3 => "3G",
            Generation::G4 => "4G",
            Generation::G5 => "5G",
        }
    }
}

impl fmt::Display for Generation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Radio access technology of a cell (the `type` field of the JSON).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CellKind {
    /// GSM (2G).
    Gsm,
    /// WCDMA / UMTS (3G).
    Wcdma,
    /// LTE (4G).
    Lte,
    /// New Radio (5G).
    Nr,
    /// CDMA (IS-95 / EV-DO).
    Cdma,
    /// TD-SCDMA (3G, China).
    Tdscdma,
    /// Anything else.
    Unknown,
}

impl CellKind {
    /// Parses the `type` string emitted by the native side (case-insensitive).
    pub fn from_type(value: &str) -> Self {
        match value.to_ascii_uppercase().as_str() {
            "GSM" => CellKind::Gsm,
            "WCDMA" | "UMTS" => CellKind::Wcdma,
            "LTE" => CellKind::Lte,
            "NR" | "5G" => CellKind::Nr,
            "CDMA" => CellKind::Cdma,
            "TDSCDMA" => CellKind::Tdscdma,
            _ => CellKind::Unknown,
        }
    }

    /// The `type` string used in JSON (`"LTE"`, `"NR"`...).
    pub fn as_type(self) -> &'static str {
        match self {
            CellKind::Gsm => "GSM",
            CellKind::Wcdma => "WCDMA",
            CellKind::Lte => "LTE",
            CellKind::Nr => "NR",
            CellKind::Cdma => "CDMA",
            CellKind::Tdscdma => "TDSCDMA",
            CellKind::Unknown => "UNKNOWN",
        }
    }

    /// Marketing generation of the technology.
    pub fn generation(self) -> Option<Generation> {
        match self {
            CellKind::Gsm | CellKind::Cdma => Some(Generation::G2),
            CellKind::Wcdma | CellKind::Tdscdma => Some(Generation::G3),
            CellKind::Lte => Some(Generation::G4),
            CellKind::Nr => Some(Generation::G5),
            CellKind::Unknown => None,
        }
    }
}

impl fmt::Display for CellKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_type())
    }
}
