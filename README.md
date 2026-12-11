<div align="center">

# 📡 dioxus-cell-info

**Plugin Dioxus 0.7 pour lire les cellules 2G / 3G / 4G / 5G, le signal, les SIM et le GPS sur Android.**
Port Rust de [`flutter_cell_info`](https://github.com/sumanrajpathak/flutter_cell_info) · pensé pour le *drive test*.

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

</div>

---

## Sommaire

1. [Fonctionnalités](#fonctionnalités)
2. [Architecture](#architecture)
3. [Installation](#installation)
4. [Utilisation](#utilisation)
5. [Référence de l'API](#référence-de-lapi)
6. [Modèle de données](#modèle-de-données)
7. [Application d'exemple : drive test](#application-dexemple--drive-test)
8. [Développer sans téléphone (feature `mock`)](#développer-sans-téléphone-feature-mock)
9. [Différences avec le plugin Flutter](#différences-avec-le-plugin-flutter)
10. [Limites connues](#limites-connues)
11. [Structure du dépôt](#structure-du-dépôt)
12. [Tests et CI](#tests-et-ci)
13. [Licence et crédits](#licence-et-crédits)

## Fonctionnalités

| Domaine | Détail |
|---|---|
| **Technologies** | GSM (2G), WCDMA/UMTS et TD-SCDMA (3G), LTE (4G), NR (5G), CDMA |
| **Cellules** | serving (primaire), **secondaire** (agrégation, jambe NR du 5G NSA), voisines |
| **Signal** | RSRP, RSRQ, SINR, RSSI, CQI, TA (LTE) · SS/CSI-RSRP/RSRQ/SINR (NR) · RSCP, Ec/No (3G) · RSSI, BER (2G) |
| **Identité** | MCC/MNC, ECI, eNB, PCI, TAC, NCI, PSC, RNC, LAC, CID, BSIC, CGI/ECGI |
| **Bande** | numéro, nom (`1800`), fréquence descendante en MHz, calculés en Rust depuis EARFCN / NR-ARFCN / UARFCN / ARFCN |
| **Réseau** | opérateur, type de données (`LTE`, `NR`, `HSPAP`…), état 5G NSA, agrégation de porteuses, itinérance |
| **SIM** | liste des SIM actives, `subscriptionId` (multi-SIM), slot, opérateur |
| **GPS** | position, vitesse, précision, cap |
| **Hook Dioxus** | `use_cell_info` : boucle de mesure exposée en signaux |
| **Dev desktop** | feature `mock` : données simulées (2G → 5G) sans téléphone |

> [!NOTE]
> iOS n'expose aucune API publique de cellules : il n'y a donc pas de backend iOS. Sur toute cible non-Android, les appels renvoient `Error::Unsupported` (ou des données simulées avec `mock`).

## Architecture

```mermaid
flowchart LR
    A[Composant Dioxus] -->|use_cell_info| B[CellInfo - Rust]
    B -->|trait Backend| C{Cible}
    C -->|Android| D[JNI bridge]
    C -->|mock| E[Données simulées]
    C -->|autre| F[Error::Unsupported]
    D --> G[CellInfoPlugin.kt]
    G --> H[TelephonyManager<br/>SubscriptionManager<br/>LocationManager]
    G -->|JSON| B
    B -->|bandes, ids dérivés,<br/>CellData| A
```

- **Kotlin** n'émet que des valeurs brutes (JSON). Les tables de bandes et les identifiants dérivés (eNB, RNC, NCC/BCC, CGI…) sont calculés **en Rust**, donc testables sur n'importe quelle machine.
- Le dossier [`android/`](android/) est un **module Gradle**. `#[manganis::ffi("android")]` (dans `src/lib.rs`) indique à `dx` de le copier dans le projet Android généré : son `AndroidManifest.xml` (permissions) est fusionné avec celui de l'application. **Rien à copier, rien à éditer à la main.**
- Le pont JNI charge `CellInfoPlugin` via le *class loader de l'Activity* (les threads natifs de Dioxus n'ont que le loader système).

## Installation

```toml
# Cargo.toml de votre application
[dependencies]
dioxus = { version = "0.7", features = [] }
dioxus-cell-info = { path = "../dioxus-cell-info" }   # ou la version publiée

[features]
default = ["mobile"]
mobile  = ["dioxus/mobile"]
desktop = ["dioxus/desktop", "dioxus-cell-info/mock"]   # UI avec données simulées
```

| Prérequis | Version |
|---|---|
| Rust | ≥ 1.85, cible `aarch64-linux-android` |
| Dioxus / `dx` CLI | 0.7.x |
| Android SDK + NDK | `minSdk` 24, `compileSdk` 34 |
| JDK | 17 |

```bash
rustup target add aarch64-linux-android
cargo install dioxus-cli --version "^0.7"
dx serve --platform android
```

> [!IMPORTANT]
> Les permissions `ACCESS_FINE_LOCATION`, `ACCESS_COARSE_LOCATION` et `READ_PHONE_STATE` sont déclarées par le module Android du plugin. Elles restent des permissions **runtime** : l'utilisateur doit les accorder (le hook affiche la boîte de dialogue au premier lancement).

## Utilisation

### Avec le hook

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

### Avec le client (sans hook)

```rust
use dioxus_cell_info::{CellInfo, LocationOptions};

let ci = CellInfo::new();
ci.request_permissions()?;                       // boîte de dialogue système
ci.start_location_updates(LocationOptions::default())?;

let cells = ci.get_cell_info()?;                 // équivalent de getCellInfo()
let sims  = ci.get_sim_info()?;                  // équivalent de getSIMInfo()
let point = ci.get_snapshot()?;                  // cellules + SIM + réseau + GPS
```

> [!WARNING]
> Les appels de `CellInfo` sont **bloquants** (aller-retour JNI). Dans une tâche asynchrone, utilisez le hook, qui les exécute via `spawn_blocking`.

## Référence de l'API

### `CellInfo`

| Méthode | Équivalent Flutter | Retour |
|---|---|---|
| `check_permissions()` | — | `PermissionStatus` |
| `request_permissions()` | — | `()` (non bloquant) |
| `get_cell_info()` | `getCellInfo` | `CellsResponse` |
| `get_cached_cell_info()` | `sharedPreference` | `Option<CellsResponse>` |
| `get_sim_info()` | `getSIMInfo` | `SimInfoResponse` |
| `get_service_info()` | — | `ServiceInfo` |
| `get_device_info()` | — | `DeviceInfo` |
| `start_location_updates(opts)` / `stop_location_updates()` | — | `()` |
| `get_location()` | — | `Option<Location>` |
| `get_snapshot()` | — | `Snapshot` |
| `export_file(nom, contenu)` | — | chemin du fichier |
| `share_text(sujet, texte)` | — | ouvre la feuille de partage |

### `use_cell_info(CellInfoConfig)`

| Champ de `CellInfoConfig` | Défaut | Rôle |
|---|---|---|
| `interval` | 1 s | délai entre deux mesures |
| `auto_start` | `true` | mesure dès le montage |
| `track_location` | `true` | active aussi le GPS |
| `location` | 1 s / 0 m | options GPS |
| `request_permissions` | `true` | demande les permissions au premier tour |

| `CellInfoHandle` (type `Copy`) | Rôle |
|---|---|
| `snapshot()`, `permissions()`, `error()`, `is_running()`, `polls()` | lecture (abonne le composant) |
| `start()`, `stop()`, `toggle()`, `request_permissions()`, `client()` | actions |

### `CellType` : accesseurs communs

`kind()`, `generation()`, `network()`, `band()`, `connection_status()`, `subscription_id()`, `channel()`, `cell_id()`, `area_code()`, `physical_id()`, `metrics()`, `primary_metric()`, `signal_dbm()`, `quality()`.

## Modèle de données

Les clés JSON suivent le plugin Flutter (`bandLTE`, `signalNR`, `primaryCellList`…).

| Type Rust | Contenu |
|---|---|
| `CellsResponse` | `primary_cell_list`, `secondary_cell_list` *(nouveau)*, `neighboring_cell_list`, `cell_data_list` |
| `CellType` | `type` + un des champs `gsm` / `wcdma` / `lte` / `nr` / `cdma` / `tdscdma` |
| `CellData` | enregistrement plat, une ligne par cellule (CSV, base de données) |
| `Snapshot` | `cells` + `sims` + `service` + `location` |
| `SignalQuality` | 5 niveaux (très faible → excellent) calculés par technologie |

Seuils de qualité (puissance en dBm) :

| Technologie | Excellent | Bon | Moyen | Faible |
|---|---|---|---|---|
| LTE / NR (RSRP) | ≥ −80 | ≥ −90 | ≥ −100 | ≥ −110 |
| WCDMA / TD-SCDMA (RSCP), GSM / CDMA (RSSI) | ≥ −70 | ≥ −85 | ≥ −100 | ≥ −110 |

## Application d'exemple : drive test

[`examples/drive-test`](examples/drive-test) est un crate indépendant qui dépend du plugin **par son chemin** (`dioxus-cell-info = { path = "../.." }`).

| Onglet | Contenu |
|---|---|
| **Live** | opérateur, type réseau, badge 2G/3G/4G/5G coloré selon le signal, cellule serving avec toutes ses métriques, voisines, filtre par génération, GPS |
| **Route** | trace GPS en SVG, points colorés par qualité du signal |
| **Stats** | min / moyenne / max par génération |
| **Export** | CSV (une ligne par cellule serving/secondaire et par mesure), enregistrement local ou partage |

```bash
cd examples/drive-test

# Sur téléphone Android (USB debugging activé)
dx serve --platform android

# Interface sur PC, mesures simulées
dx serve --platform desktop --no-default-features --features desktop
```

> [!TIP]
> Pour couvrir tous les types d'opérateurs et de technologies, lancez l'enregistrement, puis forcez le mode réseau de la SIM (2G seul, 3G, LTE, NR) dans les réglages Android. Chaque ligne du CSV porte `generation`, `type`, `mcc`, `mnc`, `band`, `channel`, `freq_mhz`, les identifiants et les mesures.

Colonnes du CSV :
`timestamp, operator, data_network, nr_state, latitude, longitude, speed_kmh, accuracy_m, generation, type, subscription_id, status, mcc, mnc, band, band_name, channel, freq_mhz, cell_id, tac_lac, pci_psc, rsrp, rsrq, sinr, ss_rsrp, ss_rsrq, ss_sinr, rscp, ecno, rssi, dbm, ta, cqi`

## Développer sans téléphone (feature `mock`)

Avec `mock`, sur une cible non-Android, `CellInfo` produit des mesures **inventées** qui changent de scénario toutes les 20 s : LTE → 5G NSA (LTE + NR secondaire) → 3G → 2G → LTE sur un autre opérateur, avec une trace GPS en boucle.

> [!CAUTION]
> Les noms d'opérateurs, identifiants de cellules et positions du mock sont fictifs. Ne les utilisez jamais comme données de mesure.

## Différences avec le plugin Flutter

| Sujet | Flutter | `dioxus-cell-info` |
|---|---|---|
| Intégration native | module à copier, manifeste à éditer | module Gradle fusionné automatiquement par `dx` |
| Bibliothèque radio | NetMonster Core (JitPack) | API du framework Android uniquement, aucune dépendance Maven |
| Bandes / fréquences | issues de NetMonster | tables Rust 3GPP (jeu de bandes courant, voir limites) |
| Cellules secondaires | mélangées aux autres | liste `secondary_cell_list` dédiée (NR du 5G NSA) |
| `mcc` / `mnc` des SIM | entiers | chaînes (zéros initiaux conservés : `"01"`) |
| `connectionStatus` | `"PrimaryConnection()"` | `PRIMARY` / `SECONDARY` / `NONE` / `UNKNOWN` |
| Champs de bande | `downlinkEarfcn`, `downlinkArfcn`… | `band.channelNumber`, `band.downlinkFrequency` unifiés |
| Champs absents | `Build.*` dans chaque `CellData` | `DeviceInfo` séparé |
| Ajouts | — | `ServiceInfo` (NSA, CA), GPS, hook, export, `mock` |

## Limites connues

> [!WARNING]
> - Le code Rust (modèles, bandes, mock, hook, pont JNI) est compilé et testé pour `aarch64-linux-android` et pour l'hôte. Le code **Kotlin** et l'application ont été écrits d'après les API Android documentées, mais **non exécutés sur un appareil** dans l'environnement de génération : testez sur un vrai téléphone avant tout usage.
> - Android 12+ : si l'utilisateur n'accorde que la localisation *approximative*, `getAllCellInfo()` peut renvoyer une liste vide. Accordez la localisation précise.
> - Android limite la fréquence de rafraîchissement des cellules ; aller sous ~1 s n'apporte rien. Les listes de cellules voisines dépendent du modem.
> - Multi-SIM : certains appareils renvoient la même liste pour chaque abonnement ; les doublons sont fusionnés et la cellule est attribuée à la SIM de données par défaut en priorité.
> - La mesure s'arrête quand l'application passe en arrière-plan (pas de service de premier plan). Prévu pour une prochaine version.
> - Tables de bandes : sous-ensemble courant (LTE ~24 bandes, NR ~22, UMTS 6, GSM 4). Une bande absente laisse `number` / `name` à `None` ; le `channelNumber` reste fourni.
> - `nrState` est lu depuis `ServiceState.toString()` (Android 11+), le format n'étant pas garanti par l'API : traitez-le comme indicatif.
> - Pas de backend iOS.

## Structure du dépôt

```text
dioxus-cell-info/
├── Cargo.toml
├── README.md · CHANGELOG.md · LICENSE · NOTICE.md
├── src/
│   ├── lib.rs               # API publique + #[manganis::ffi("android")]
│   ├── plugin.rs            # CellInfo (client)
│   ├── hooks.rs             # use_cell_info
│   ├── bands.rs             # EARFCN / NR-ARFCN / UARFCN / ARFCN -> bande + MHz
│   ├── quality.rs           # SignalQuality
│   ├── android_bridge.rs    # JNI (cfg android)
│   ├── models/              # CellType, CellData, CellsResponse, Snapshot…
│   └── platform/            # android.rs · mock.rs · unsupported.rs
├── android/                 # module Gradle (Kotlin + manifeste)
│   ├── build.gradle.kts · consumer-rules.pro
│   └── src/main/{AndroidManifest.xml, kotlin/dev/dioxus/cellinfo/*.kt}
├── examples/drive-test/     # app de drive test (crate autonome, dépendance par path)
└── .github/workflows/ci.yml
```

## Tests et CI

```bash
cargo test --features mock                          # modèles, bandes, qualité, JSON
cargo check --target aarch64-linux-android          # pont JNI et ffi Android
cd examples/drive-test && cargo check --target aarch64-linux-android
```

## Licence et crédits

MIT, voir [`LICENSE`](LICENSE). Le modèle de données et les noms de clés JSON reprennent ceux de
[`flutter_cell_info`](https://github.com/sumanrajpathak/flutter_cell_info) et
[`FlutterCellInfo`](https://github.com/eslamfaisal/FlutterCellInfo) (BSD 2-Clause) ; aucun code n'a été copié. Détails dans [`NOTICE.md`](NOTICE.md).
