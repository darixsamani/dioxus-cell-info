//! Signal quality buckets, handy for colouring a UI or filtering a drive test.

use serde::{Deserialize, Serialize};

/// Five-step quality scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SignalQuality {
    /// Almost no usable signal.
    VeryPoor,
    /// Poor, calls and data are likely to drop.
    Poor,
    /// Usable.
    Fair,
    /// Good.
    Good,
    /// Excellent, at the cell centre.
    Excellent,
}

impl SignalQuality {
    /// Human readable English label.
    pub fn label(self) -> &'static str {
        match self {
            SignalQuality::VeryPoor => "Very poor",
            SignalQuality::Poor => "Poor",
            SignalQuality::Fair => "Fair",
            SignalQuality::Good => "Good",
            SignalQuality::Excellent => "Excellent",
        }
    }

    /// Stable CSS-friendly identifier (`"very-poor"`, `"excellent"`...).
    pub fn css_class(self) -> &'static str {
        match self {
            SignalQuality::VeryPoor => "very-poor",
            SignalQuality::Poor => "poor",
            SignalQuality::Fair => "fair",
            SignalQuality::Good => "good",
            SignalQuality::Excellent => "excellent",
        }
    }

    /// Buckets a power measurement (dBm) using the given thresholds, which are
    /// the lower bounds of *excellent*, *good*, *fair* and *poor*.
    pub fn from_dbm(dbm: f64, thresholds: [f64; 4]) -> Self {
        if dbm >= thresholds[0] {
            SignalQuality::Excellent
        } else if dbm >= thresholds[1] {
            SignalQuality::Good
        } else if dbm >= thresholds[2] {
            SignalQuality::Fair
        } else if dbm >= thresholds[3] {
            SignalQuality::Poor
        } else {
            SignalQuality::VeryPoor
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buckets() {
        let lte = [-80.0, -90.0, -100.0, -110.0];
        assert_eq!(
            SignalQuality::from_dbm(-75.0, lte),
            SignalQuality::Excellent
        );
        assert_eq!(SignalQuality::from_dbm(-95.0, lte), SignalQuality::Fair);
        assert_eq!(
            SignalQuality::from_dbm(-120.0, lte),
            SignalQuality::VeryPoor
        );
        assert!(SignalQuality::Good > SignalQuality::Poor);
    }
}
