<div align="center">

# 📡 dioxus-cell-info

**Dioxus 0.7 plugin to read 2G / 3G / 4G / 5G cells, signal, SIMs and GPS on Android.**
Rust port of [`flutter_cell_info`](https://github.com/sumanrajpathak/flutter_cell_info) · built for *drive testing*.

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Dioxus](https://img.shields.io/badge/Dioxus-0.7-0F172A?style=for-the-badge&logo=rust&logoColor=38BDF8)
![Kotlin](https://img.shields.io/badge/Kotlin-7F52FF?style=for-the-badge&logo=kotlin&logoColor=white)
![Android](https://img.shields.io/badge/Android-API%2024%2B-3DDC84?style=for-the-badge&logo=android&logoColor=white)
![Gradle](https://img.shields.io/badge/Gradle-02303A?style=for-the-badge&logo=gradle&logoColor=white)
![JNI](https://img.shields.io/badge/JNI-0.21-E76F00?style=for-the-badge&logo=openjdk&logoColor=white)
![Serde](https://img.shields.io/badge/Serde-JSON-DEA584?style=for-the-badge&logo=json&logoColor=black)
![Tokio](https://img.shields.io/badge/Tokio-async-1F2937?style=for-the-badge&logo=rust&logoColor=white)
![CSS3](https://img.shields.io/badge/CSS3-1572B6?style=for-the-badge&logo=css3&logoColor=white)
![GitHub Actions](https://img.shields.io/badge/CI-GitHub%20Actions-2088FF?style=for-the-badge&logo=githubactions&logoColor=white)
![License](https://img.shields.io/badge/License-MIT-yellow?style=for-the-badge)
[![Crates.io](https://img.shields.io/crates/v/dioxus-cell-info?style=for-the-badge&logo=rust&logoColor=white)](https://crates.io/crates/dioxus-cell-info)
[![Build](https://img.shields.io/github/actions/workflow/status/darixsamani/dioxus-cell-info/ci.yml?branch=main&style=for-the-badge&logo=githubactions&logoColor=white)](https://github.com/darixsamani/dioxus-cell-info/actions/workflows/ci.yml)

</div>

---

## Table of contents

1. [Features](#features)
2. [Architecture](#architecture)
3. [Installation](#installation)
4. [Usage](#usage)
5. [API reference](#api-reference)
6. [Data model](#data-model)
7. [Example app: drive test](#example-app-drive-test)
8. [Developing without a phone (`mock` feature)](#developing-without-a-phone-mock-feature)
9. [Differences from the Flutter plugin](#differences-from-the-flutter-plugin)
10. [Known limitations](#known-limitations)
11. [Repository structure](#repository-structure)
12. [Tests and CI](#tests-and-ci)
13. [License and credits](#license-and-credits)

## Features

| Area | Details |
|---|---|
| **Technologies** | GSM (2G), WCDMA/UMTS and TD-SCDMA (3G), LTE (4G), NR (5G), CDMA |
| **Cells** | serving (primary), **secondary** (carrier aggregation, NR leg of 5G NSA), neighboring |
| **Signal** | RSRP, RSRQ, SINR, RSSI, CQI, TA (LTE) · SS/CSI-RSRP/RSRQ/SINR (NR) · RSCP, Ec/No (3G) · RSSI, BER (2G) |
| **Identity** | MCC/MNC, ECI, eNB, PCI, TAC, NCI, PSC, RNC, LAC, CID, BSIC, CGI/ECGI |
| **Band** | number, name (`1800`), downlink frequency in MHz, computed in Rust from EARFCN / NR-ARFCN / UARFCN / ARFCN |
| **Network** | operator, data type (`LTE`, `NR`, `HSPAP`…), 5G NSA state, carrier aggregation, roaming |
| **SIM** | list of active SIMs, `subscriptionId` (multi-SIM), slot, operator |
| **GPS** | position, speed, accuracy, bearing |
| **Dioxus hook** | `use_cell_info`: measurement loop exposed as signals |
| **Desktop dev** | `mock` feature: simulated data (2G → 5G) without a phone |

> [!NOTE]
> iOS exposes no public cell API, so there is no iOS backend. On any non-Android target, calls return `Error::Unsupported` (or simulated data with `mock`).

## Architecture

```mermaid
flowchart LR
    A[Dioxus component] -->|use_cell_info| B[CellInfo - Rust]
    B -->|trait Backend| C{Target}
    C -->|Android| D[JNI bridge]
    C -->|mock| E[Simulated data]
    C -->|other| F[Error::Unsupported]
    D --> G[CellInfoPlugin.kt]
    G --> H[TelephonyManager<br/>SubscriptionManager<br/>LocationManager]
    G -->|JSON| B
    B -->|bands, derived IDs,<br/>CellData| A
```

- **Kotlin** only emits raw values (JSON). Band tables and derived identifiers (eNB, RNC, NCC/BCC, CGI…) are computed **in Rust**, so they can be tested on any machine.
- The [`android/`](android/) folder is a **Gradle module**. `#[manganis::ffi("android")]` (in `src/lib.rs`) tells `dx` to copy it into the generated Android project: its `AndroidManifest.xml` (permissions) is merged with the application's. **Nothing to copy, nothing to edit by hand.**
- The JNI bridge loads `CellInfoPlugin` through the *Activity's class loader* (Dioxus native threads only have the system loader).

## Installation

```toml
# Your application's Cargo.toml
[dependencies]
dioxus = { version = "0.7", features = [] }
dioxus-cell-info = { path = "../dioxus-cell-info" }   # or the published version

[features]
default = ["mobile"]
mobile  = ["dioxus/mobile"]
desktop = ["dioxus/desktop", "dioxus-cell-info/mock"]   # UI with simulated data
```

| Requirement | Version |
|---|---|
| Rust | ≥ 1.85, target `aarch64-linux-android` |
| Dioxus / `dx` CLI | 0.7.x |
| Android SDK + NDK | `minSdk` 24, `compileSdk` 34 |
| JDK | 17 |

```bash
rustup target add aarch64-linux-android
cargo install dioxus-cli --version "^0.7"
dx serve --platform android
```

> [!IMPORTANT]
> The `ACCESS_FINE_LOCATION`, `ACCESS_COARSE_LOCATION` and `READ_PHONE_STATE` permissions are declared by the plugin's Android module. They remain **runtime** permissions: the user must grant them (the hook shows the dialog on first launch).

## Usage

### With the hook

```rust
use dioxus::prelude::*;
use dioxus_cell_info::{use_cell_info, CellInfoConfig};

fn main() { dioxus::launch(App); }

#[component]
fn App() -> Element {
    let cell = use_cell_info(CellInfoConfig::default());

    rsx! {
        if let Some(snap) = cell.snapshot() {
            if let Some(c) = snap.cells.serving() {
                p {
                    "{c.generation().map(|g| g.label()).unwrap_or(\"?\")} · "
                    "{c.primary_metric().map(|m| m.value).unwrap_or(0.0)} dBm"
                }
            }
        } else if let Some(e) = cell.error() {
            p { "{e}" }
        }
    }
}
```

### With the client (no hook)

```rust
use dioxus_cell_info::{CellInfo, LocationOptions};

let ci = CellInfo::new();
ci.request_permissions()?;                       // system dialog
ci.start_location_updates(LocationOptions::default())?;

let cells = ci.get_cell_info()?;                 // equivalent of getCellInfo()
let sims  = ci.get_sim_info()?;                  // equivalent of getSIMInfo()
let point = ci.get_snapshot()?;                  // cells + SIMs + network + GPS
```

> [!WARNING]
> `CellInfo` calls are **blocking** (JNI round-trip). In an async task, use the hook, which runs them via `spawn_blocking`.

## API reference

### `CellInfo`

| Method | Flutter equivalent | Returns |
|---|---|---|
| `check_permissions()` | — | `PermissionStatus` |
| `request_permissions()` | — | `()` (non-blocking) |
| `get_cell_info()` | `getCellInfo` | `CellsResponse` |
| `get_cached_cell_info()` | `sharedPreference` | `Option<CellsResponse>` |
| `get_sim_info()` | `getSIMInfo` | `SimInfoResponse` |
| `get_service_info()` | — | `ServiceInfo` |
| `get_device_info()` | — | `DeviceInfo` |
| `start_location_updates(opts)` / `stop_location_updates()` | — | `()` |
| `get_location()` | — | `Option<Location>` |
| `get_snapshot()` | — | `Snapshot` |
| `export_file(name, content)` | — | file path |
| `share_text(subject, text)` | — | opens the share sheet |

### `use_cell_info(CellInfoConfig)`

| `CellInfoConfig` field | Default | Purpose |
|---|---|---|
| `interval` | 1 s | delay between two measurements |
| `auto_start` | `true` | measure as soon as mounted |
| `track_location` | `true` | also enables GPS |
| `location` | 1 s / 0 m | GPS options |
| `request_permissions` | `true` | requests permissions on the first iteration |

| `CellInfoHandle` (`Copy` type) | Purpose |
|---|---|
| `snapshot()`, `permissions()`, `error()`, `is_running()`, `polls()` | read (subscribes the component) |
| `start()`, `stop()`, `toggle()`, `request_permissions()`, `client()` | actions |

### `CellType`: common accessors

`kind()`, `generation()`, `network()`, `band()`, `connection_status()`, `subscription_id()`, `channel()`, `cell_id()`, `area_code()`, `physical_id()`, `metrics()`, `primary_metric()`, `signal_dbm()`, `quality()`.

## Data model

JSON keys follow the Flutter plugin (`bandLTE`, `signalNR`, `primaryCellList`…).

| Rust type | Contents |
|---|---|
| `CellsResponse` | `primary_cell_list`, `secondary_cell_list` *(new)*, `neighboring_cell_list`, `cell_data_list` |
| `CellType` | `type` + one of the `gsm` / `wcdma` / `lte` / `nr` / `cdma` / `tdscdma` fields |
| `CellData` | flat record, one row per cell (CSV, database) |
| `Snapshot` | `cells` + `sims` + `service` + `location` |
| `SignalQuality` | 5 levels (very poor → excellent) computed per technology |

Quality thresholds (power in dBm):

| Technology | Excellent | Good | Fair | Poor |
|---|---|---|---|---|
| LTE / NR (RSRP) | ≥ −80 | ≥ −90 | ≥ −100 | ≥ −110 |
| WCDMA / TD-SCDMA (RSCP), GSM / CDMA (RSSI) | ≥ −70 | ≥ −85 | ≥ −100 | ≥ −110 |

## Example app: drive test

[`examples/drive-test`](examples/drive-test) is a standalone crate that depends on the plugin **by path** (`dioxus-cell-info = { path = "../.." }`).

| Tab | Contents |
|---|---|
| **Live** | operator, network type, 2G/3G/4G/5G badge colored by signal, serving cell with all its metrics, neighbors, filter by generation, GPS |
| **Route** | GPS trace in SVG, points colored by signal quality |
| **Stats** | min / average / max per generation |
| **Export** | CSV (one row per serving/secondary cell and per measurement), local save or share |

```bash
cd examples/drive-test

# On an Android phone (USB debugging enabled)
dx serve --platform android --device

# UI on PC, simulated measurements
dx serve --platform desktop --no-default-features --features desktop
```

> [!TIP]
> To cover all operator types and technologies, start recording, then force the SIM's network mode (2G only, 3G, LTE, NR) in the Android settings. Each CSV row carries `generation`, `type`, `mcc`, `mnc`, `band`, `channel`, `freq_mhz`, the identifiers and the measurements.

CSV columns:
`timestamp, operator, data_network, nr_state, latitude, longitude, speed_kmh, accuracy_m, generation, type, subscription_id, status, mcc, mnc, band, band_name, channel, freq_mhz, cell_id, tac_lac, pci_psc, rsrp, rsrq, sinr, ss_rsrp, ss_rsrq, ss_sinr, rscp, ecno, rssi, dbm, ta, cqi`

## Developing without a phone (`mock` feature)

With `mock`, on a non-Android target, `CellInfo` produces **made-up** measurements that change scenario every 20 s: LTE → 5G NSA (LTE + secondary NR) → 3G → 2G → LTE on another operator, with a looping GPS trace.

> [!CAUTION]
> The mock's operator names, cell identifiers and positions are fictitious. Never use them as measurement data.

## Differences from the Flutter plugin

| Topic | Flutter | `dioxus-cell-info` |
|---|---|---|
| Native integration | module to copy, manifest to edit | Gradle module merged automatically by `dx` |
| Radio library | NetMonster Core (JitPack) | Android framework APIs only, no Maven dependency |
| Bands / frequencies | from NetMonster | Rust 3GPP tables (common band set, see limitations) |
| Secondary cells | mixed with the others | dedicated `secondary_cell_list` (NR of 5G NSA) |
| SIM `mcc` / `mnc` | integers | strings (leading zeros preserved: `"01"`) |
| `connectionStatus` | `"PrimaryConnection()"` | `PRIMARY` / `SECONDARY` / `NONE` / `UNKNOWN` |
| Band fields | `downlinkEarfcn`, `downlinkArfcn`… | unified `band.channelNumber`, `band.downlinkFrequency` |
| Missing fields | `Build.*` in every `CellData` | separate `DeviceInfo` |
| Additions | — | `ServiceInfo` (NSA, CA), GPS, hook, export, `mock` |

## Known limitations

> [!WARNING]
> - The Rust code (models, bands, mock, hook, JNI bridge) is compiled and tested for `aarch64-linux-android` and for the host. The **Kotlin** code and the app were written from the documented Android APIs but **not run on a device** in the generation environment: test on a real phone before any use.
> - Android 12+: if the user only grants *approximate* location, `getAllCellInfo()` may return an empty list. Grant precise location.
> - Android limits the cell refresh rate; going below ~1 s brings nothing. Neighbor cell lists depend on the modem.
> - Multi-SIM: some devices return the same list for every subscription; duplicates are merged and the cell is assigned to the default data SIM first.
> - Measurement stops when the app goes to the background (no foreground service). Planned for a future version.
> - Band tables: a common subset (LTE ~24 bands, NR ~22, UMTS 6, GSM 4). A missing band leaves `number` / `name` as `None`; `channelNumber` is still provided.
> - `nrState` is read from `ServiceState.toString()` (Android 11+), as the format is not guaranteed by the API: treat it as indicative.
> - No iOS backend.

## Repository structure

```text
dioxus-cell-info/
├── Cargo.toml
├── README.md · CHANGELOG.md · LICENSE · NOTICE.md
├── src/
│   ├── lib.rs               # public API + #[manganis::ffi("android")]
│   ├── plugin.rs            # CellInfo (client)
│   ├── hooks.rs             # use_cell_info
│   ├── bands.rs             # EARFCN / NR-ARFCN / UARFCN / ARFCN -> band + MHz
│   ├── quality.rs           # SignalQuality
│   ├── android_bridge.rs    # JNI (cfg android)
│   ├── models/              # CellType, CellData, CellsResponse, Snapshot…
│   └── platform/            # android.rs · mock.rs · unsupported.rs
├── android/                 # Gradle module (Kotlin + manifest)
│   ├── build.gradle.kts · consumer-rules.pro
│   └── src/main/{AndroidManifest.xml, kotlin/dev/dioxus/cellinfo/*.kt}
├── examples/drive-test/     # drive test app (standalone crate, path dependency)
└── .github/workflows/ci.yml
```

## Tests and CI

```bash
cargo test --features mock                          # models, bands, quality, JSON
cargo check --target aarch64-linux-android          # JNI bridge and Android ffi
cd examples/drive-test && cargo check --target aarch64-linux-android
```

## License and credits

MIT, see [`LICENSE`](LICENSE). The data model and JSON key names follow those of
[`flutter_cell_info`](https://github.com/sumanrajpathak/flutter_cell_info) and
[`FlutterCellInfo`](https://github.com/eslamfaisal/FlutterCellInfo) (BSD 2-Clause); no code was copied. Details in [`NOTICE.md`](NOTICE.md).