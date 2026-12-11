//! Channel number -> band / frequency resolution.
//!
//! The Kotlin side only reports raw channel numbers (ARFCN, UARFCN, EARFCN,
//! NR-ARFCN). Everything else is computed here, in Rust, which keeps the
//! tables unit-testable on any host. Sources: 3GPP TS 36.101 (LTE),
//! TS 38.104 (NR), TS 25.101 (UMTS) and TS 45.005 (GSM).

/// Resolved band: number, nominal name, downlink frequency in MHz.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedBand {
    /// 3GPP band number (GSM: 850, 900, 1800 or 1900).
    pub number: i32,
    /// Nominal name (`"1800"`).
    pub name: String,
    /// Downlink centre frequency in MHz, when it can be derived.
    pub frequency: Option<f64>,
}

// (band, F_DL_low MHz, N_Offs-DL, N_DL min, N_DL max)
const LTE_BANDS: &[(i32, f64, i64, i64, i64)] = &[
    (1, 2110.0, 0, 0, 599),
    (2, 1930.0, 600, 600, 1199),
    (3, 1805.0, 1200, 1200, 1949),
    (4, 2110.0, 1950, 1950, 2399),
    (5, 869.0, 2400, 2400, 2649),
    (7, 2620.0, 2750, 2750, 3449),
    (8, 925.0, 3450, 3450, 3799),
    (12, 729.0, 5010, 5010, 5179),
    (13, 746.0, 5180, 5180, 5279),
    (17, 734.0, 5730, 5730, 5849),
    (18, 860.0, 5850, 5850, 5999),
    (19, 875.0, 6000, 6000, 6149),
    (20, 791.0, 6150, 6150, 6449),
    (25, 1930.0, 8040, 8040, 8689),
    (26, 859.0, 8690, 8690, 9039),
    (28, 758.0, 9210, 9210, 9659),
    (38, 2570.0, 37750, 37750, 38249),
    (39, 1880.0, 38250, 38250, 38649),
    (40, 2300.0, 38650, 38650, 39649),
    (41, 2496.0, 39650, 39650, 41589),
    (42, 3400.0, 41590, 41590, 43589),
    (43, 3600.0, 43590, 43590, 45589),
    (66, 2110.0, 66436, 66436, 67335),
    (71, 617.0, 68586, 68586, 68935),
];

fn lte_nominal(band: i32) -> &'static str {
    match band {
        1 => "2100",
        2 => "1900",
        3 => "1800",
        4 => "1700",
        5 => "850",
        7 => "2600",
        8 => "900",
        12 | 13 | 17 | 28 => "700",
        18..=20 => "800",
        25 => "1900",
        26 => "850",
        38 => "2600",
        39 => "1900",
        40 => "2300",
        41 => "2500",
        42 => "3500",
        43 => "3700",
        66 => "1700",
        71 => "600",
        _ => "",
    }
}

/// Resolves an LTE EARFCN (downlink).
pub fn lte_band(earfcn: i64) -> Option<ResolvedBand> {
    LTE_BANDS
        .iter()
        .find(|(_, _, _, lo, hi)| (*lo..=*hi).contains(&earfcn))
        .map(|(band, f_low, offs, _, _)| ResolvedBand {
            number: *band,
            name: lte_nominal(*band).to_string(),
            frequency: Some(round3(f_low + 0.1 * (earfcn - offs) as f64)),
        })
}

/// Converts an NR-ARFCN to a frequency in MHz (TS 38.104, global raster).
pub fn nr_arfcn_to_mhz(nrarfcn: i64) -> Option<f64> {
    let n = nrarfcn as f64;
    match nrarfcn {
        0..=599_999 => Some(round3(0.005 * n)),
        600_000..=2_016_666 => Some(round3(3000.0 + 0.015 * (n - 600_000.0))),
        2_016_667..=3_279_165 => Some(round3(24_250.08 + 0.060 * (n - 2_016_667.0))),
        _ => None,
    }
}

// (band, DL low MHz, DL high MHz, nominal name)
const NR_BANDS: &[(i32, f64, f64, &str)] = &[
    (1, 2110.0, 2170.0, "2100"),
    (2, 1930.0, 1990.0, "1900"),
    (3, 1805.0, 1880.0, "1800"),
    (5, 869.0, 894.0, "850"),
    (7, 2620.0, 2690.0, "2600"),
    (8, 925.0, 960.0, "900"),
    (12, 729.0, 746.0, "700"),
    (20, 791.0, 821.0, "800"),
    (25, 1930.0, 1995.0, "1900"),
    (28, 758.0, 803.0, "700"),
    (38, 2570.0, 2620.0, "2600"),
    (40, 2300.0, 2400.0, "2300"),
    (41, 2496.0, 2690.0, "2500"),
    (66, 2110.0, 2200.0, "1700"),
    (71, 617.0, 652.0, "600"),
    (77, 3300.0, 4200.0, "3700"),
    (78, 3300.0, 3800.0, "3500"),
    (79, 4400.0, 5000.0, "4700"),
    (257, 26_500.0, 29_500.0, "28000"),
    (258, 24_250.0, 27_500.0, "26000"),
    (260, 37_000.0, 40_000.0, "39000"),
    (261, 27_500.0, 28_350.0, "28000"),
];

/// Resolves an NR-ARFCN. When several bands overlap (n77 / n78) the narrowest wins.
pub fn nr_band(nrarfcn: i64) -> Option<ResolvedBand> {
    let freq = nr_arfcn_to_mhz(nrarfcn)?;
    NR_BANDS
        .iter()
        .filter(|(_, lo, hi, _)| freq >= *lo && freq <= *hi)
        .min_by(|a, b| (a.2 - a.1).total_cmp(&(b.2 - b.1)))
        .map(|(band, _, _, name)| ResolvedBand {
            number: *band,
            name: (*name).to_string(),
            frequency: Some(freq),
        })
}

// (band, UARFCN min, UARFCN max, DL offset MHz, nominal name); F = N / 5 + offset
const UMTS_BANDS: &[(i32, i64, i64, f64, &str)] = &[
    (1, 10_562, 10_838, 0.0, "2100"),
    (2, 9_662, 9_938, 1850.1, "1900"),
    (3, 1_162, 1_513, 1575.0, "1800"),
    (4, 1_537, 1_738, 1805.0, "1700"),
    (5, 4_357, 4_458, 670.1, "850"),
    (8, 2_937, 3_088, 340.0, "900"),
];

/// Resolves a UMTS UARFCN (downlink).
pub fn umts_band(uarfcn: i64) -> Option<ResolvedBand> {
    UMTS_BANDS
        .iter()
        .find(|(_, lo, hi, _, _)| (*lo..=*hi).contains(&uarfcn))
        .map(|(band, _, _, offset, name)| ResolvedBand {
            number: *band,
            name: (*name).to_string(),
            frequency: Some(round3(uarfcn as f64 / 5.0 + offset)),
        })
}

/// Resolves a GSM ARFCN. ARFCN 512-810 exist in both DCS 1800 and PCS 1900:
/// the MCC decides (North America, `3xx` -> PCS 1900).
pub fn gsm_band(arfcn: i64, mcc: Option<&str>) -> Option<ResolvedBand> {
    let americas = mcc
        .and_then(|m| m.parse::<u32>().ok())
        .map(|m| (300..400).contains(&m))
        .unwrap_or(false);
    let (number, name, dl): (i32, &str, Option<f64>) = match arfcn {
        128..=251 => (850, "GSM 850", Some(869.2 + 0.2 * (arfcn - 128) as f64)),
        1..=124 => (900, "GSM 900", Some(935.0 + 0.2 * arfcn as f64)),
        975..=1023 => (900, "GSM 900", Some(925.2 + 0.2 * (arfcn - 975) as f64)),
        512..=810 if americas => (1900, "PCS 1900", Some(1930.2 + 0.2 * (arfcn - 512) as f64)),
        512..=885 => (1800, "DCS 1800", Some(1805.2 + 0.2 * (arfcn - 512) as f64)),
        _ => return None,
    };
    Some(ResolvedBand {
        number,
        name: name.to_string(),
        frequency: dl.map(round3),
    })
}

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lte_examples() {
        let b3 = lte_band(1300).unwrap();
        assert_eq!((b3.number, b3.frequency), (3, Some(1815.0)));
        assert_eq!(b3.name, "1800");
        let b20 = lte_band(6300).unwrap();
        assert_eq!((b20.number, b20.frequency), (20, Some(806.0)));
        assert!(lte_band(99_999).is_none());
    }

    #[test]
    fn nr_examples() {
        assert_eq!(nr_arfcn_to_mhz(633_334), Some(3500.01));
        assert_eq!(nr_band(633_334).unwrap().number, 78);
        assert_eq!(nr_band(520_000).unwrap().number, 38);
        assert!(nr_arfcn_to_mhz(4_000_000).is_none());
    }

    #[test]
    fn umts_examples() {
        let b1 = umts_band(10_700).unwrap();
        assert_eq!((b1.number, b1.frequency), (1, Some(2140.0)));
        assert_eq!(umts_band(3_000).unwrap().number, 8);
    }

    #[test]
    fn gsm_examples() {
        assert_eq!(gsm_band(60, Some("624")).unwrap().number, 900);
        assert_eq!(gsm_band(600, Some("624")).unwrap().number, 1800);
        assert_eq!(gsm_band(600, Some("310")).unwrap().number, 1900);
        assert_eq!(gsm_band(150, None).unwrap().number, 850);
    }
}
