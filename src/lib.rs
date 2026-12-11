//! # dioxus-cell-info
//!
//! Cellular network information for [Dioxus](https://dioxuslabs.com) 0.7 apps:
//! serving / secondary / neighbouring cells of every technology (2G GSM,
//! 3G WCDMA / TD-SCDMA, 4G LTE, 5G NR, CDMA), signal strength, band and
//! frequency, active SIMs, network type, NSA 5G state, carrier aggregation and
//! GPS: everything needed to build a *drive test* app.
//!
//! It is a Rust port of the Flutter plugins
//! [`flutter_cell_info`](https://github.com/sumanrajpathak/flutter_cell_info) and
//! [`FlutterCellInfo`](https://github.com/eslamfaisal/FlutterCellInfo): same data
//! model and JSON keys, but the native side is a small Kotlin class built by
//! `dx` straight from this crate (no Flutter, no Gradle module to copy, no
//! manifest to edit).
//!
//! ## Quick start
//!
//! ```ignore
//! use dioxus::prelude::*;
//! use dioxus_cell_info::{use_cell_info, CellInfoConfig};
//!
//! fn App() -> Element {
//!     let cell = use_cell_info(CellInfoConfig::default());
//!     rsx! {
//!         if let Some(snap) = cell.snapshot() {
//!             if let Some(serving) = snap.cells.serving() {
//!                 p { "{serving.kind()} {serving.generation().map(|g| g.label()).unwrap_or(\"?\")}" }
//!             }
//!         }
//!     }
//! }
//! ```
//!
//! ## Platforms
//!
//! | Target | Backend |
//! |--------|---------|
//! | Android | real data (Kotlin + JNI) |
//! | Desktop / others + feature `mock` | simulated data |
//! | everything else | every call returns [`Error::Unsupported`] |
//!
//! iOS exposes no public cell API, so there is no iOS backend.

#![warn(missing_docs)]

mod bands;
mod error;
mod hooks;
mod models;
mod platform;
mod plugin;
mod quality;

#[cfg(target_os = "android")]
mod android_bridge;

pub use bands::{gsm_band, lte_band, nr_arfcn_to_mhz, nr_band, umts_band, ResolvedBand};
pub use error::{Error, Result};
pub use hooks::{use_cell_info, CellInfoConfig, CellInfoHandle};
pub use models::*;
pub use platform::Platform;
pub use plugin::CellInfo;
pub use quality::SignalQuality;

/// Tells `dx` about the `android/` directory next to this crate's `Cargo.toml`.
///
/// `#[manganis::ffi]` embeds the directory's path in the binary the same way
/// assets are embedded. When `dx` builds for Android it copies it into the
/// generated Gradle project as a library module: the module's
/// `AndroidManifest.xml` (location + phone-state permissions) is merged into
/// the app's, and its Kotlin ends up in the APK. The type declared here only
/// gives the module a name; the calls go through [`android_bridge`].
#[cfg(target_os = "android")]
#[allow(dead_code)]
mod gradle_module {
    #[manganis::ffi("android")]
    extern "Kotlin" {
        pub type DioxusCellInfo;
    }
}
