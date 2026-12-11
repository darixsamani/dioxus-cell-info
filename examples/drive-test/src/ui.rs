//! UI components of the drive-test app.

use crate::session;
use dioxus::prelude::*;
use dioxus_cell_info::{CellInfo, CellType, Generation, PermissionStatus, Snapshot};

fn num(v: f64) -> String {
    format!("{v:.0}")
}

/// `"B3 (1800) · EARFCN 1300 · 1815 MHz"`.
fn band_line(c: &CellType) -> String {
    let mut parts = Vec::new();
    if let Some(b) = c.band() {
        match (b.number, &b.name) {
            (Some(n), Some(name)) if !name.is_empty() => parts.push(format!("B{n} ({name})")),
            (Some(n), _) => parts.push(format!("B{n}")),
            _ => {}
        }
        if let Some(ch) = b.channel_number {
            parts.push(format!("ch {ch}"));
        }
        if let Some(f) = b.downlink_frequency {
            parts.push(format!("{f:.1} MHz"));
        }
    }
    if parts.is_empty() {
        "band unknown".into()
    } else {
        parts.join(" · ")
    }
}

fn operator_of(c: &CellType) -> String {
    c.network()
        .and_then(|n| n.plmn())
        .unwrap_or_else(|| "-".into())
}

fn gen_label(c: &CellType) -> &'static str {
    c.generation().map(Generation::label).unwrap_or("?")
}

#[component]
pub fn StatusBar(
    snapshot: Option<Snapshot>,
    error: Option<String>,
    permissions: PermissionStatus,
    running: bool,
    on_request: EventHandler<()>,
    on_toggle: EventHandler<()>,
) -> Element {
    let serving = snapshot.as_ref().and_then(|s| s.cells.serving());
    let generation = snapshot
        .as_ref()
        .and_then(|s| s.cells.serving_generation())
        .map(Generation::label)
        .unwrap_or("--");
    let service = snapshot.as_ref().and_then(|s| s.service.clone());
    let operator = snapshot
        .as_ref()
        .and_then(|s| s.operator_name())
        .unwrap_or_else(|| "No operator".into());
    let net = service
        .as_ref()
        .and_then(|s| s.data_network_type.clone())
        .unwrap_or_default();
    let nsa = snapshot.as_ref().map(|s| s.cells.is_nsa()).unwrap_or(false);
    let quality = serving
        .and_then(|c| c.quality())
        .map(|q| q.css_class())
        .unwrap_or("none");
    rsx! {
        header { class: "status",
            div { class: "gen {quality}", "{generation}" }
            div { class: "who",
                strong { "{operator}" }
                small {
                    "{net}"
                    if nsa { " · 5G NSA" }
                    if service.as_ref().and_then(|s| s.carrier_aggregation) == Some(true) { " · CA" }
                    if service.as_ref().and_then(|s| s.is_roaming) == Some(true) { " · roaming" }
                }
            }
            button { class: "ghost", onclick: move |_| on_toggle.call(()),
                if running { "Pause" } else { "Resume" }
            }
        }
        if !permissions.can_read_cells() {
            div { class: "banner warn",
                "Location and phone permissions are needed to read the cells."
                button { onclick: move |_| on_request.call(()), "Grant" }
            }
        } else if let Some(e) = error {
            div { class: "banner err", "{e}" }
        }
    }
}

#[component]
pub fn RecordBar(recording: Signal<bool>, count: usize) -> Element {
    let on = *recording.read();
    rsx! {
        div { class: "record",
            button {
                class: if on { "rec on" } else { "rec" },
                onclick: move |_| {
                    let next = !*recording.peek();
                    recording.set(next);
                },
                if on { "■ Stop recording" } else { "● Start recording" }
            }
            span { class: "count", "{count} samples" }
        }
    }
}

#[component]
pub fn GenerationFilter(selected: Signal<Option<Generation>>) -> Element {
    let current = *selected.read();
    rsx! {
        div { class: "chips",
            button {
                class: if current.is_none() { "chip active" } else { "chip" },
                onclick: move |_| selected.set(None),
                "All"
            }
            for g in Generation::ALL {
                button {
                    class: if current == Some(g) { "chip active" } else { "chip" },
                    onclick: move |_| selected.set(Some(g)),
                    "{g.label()}"
                }
            }
        }
    }
}

#[component]
fn CellCard(cell: CellType, big: bool) -> Element {
    let quality = cell.quality().map(|q| q.css_class()).unwrap_or("none");
    let main = cell.primary_metric();
    let status = cell
        .connection_status()
        .map(|s| format!("{s:?}").to_uppercase())
        .unwrap_or_default();
    let kind = cell.kind();
    let id_name = cell.physical_id_name();
    let rest: Vec<(String, String)> = cell
        .metrics()
        .into_iter()
        .skip(1)
        .map(|m| (m.name.to_string(), format!("{} {}", num(m.value), m.unit)))
        .collect();
    rsx! {
        article { class: if big { "cell big {quality}" } else { "cell {quality}" },
            div { class: "cell-head",
                span { class: "tech", "{gen_label(&cell)} {kind}" }
                span { class: "plmn", "{operator_of(&cell)}" }
                if !status.is_empty() { span { class: "status-tag", "{status}" } }
            }
            if let Some(m) = main {
                div { class: "main-metric",
                    span { class: "value", "{num(m.value)}" }
                    span { class: "unit", "{m.unit}" }
                    span { class: "name", "{m.name}" }
                }
            }
            div { class: "band", "{band_line(&cell)}" }
            div { class: "ids",
                if let Some(id) = cell.cell_id() { span { "CI {id}" } }
                if let Some(v) = cell.area_code() { span { "TAC/LAC {v}" } }
                if let Some(v) = cell.physical_id() { span { "{id_name} {v}" } }
            }
            if big && !rest.is_empty() {
                div { class: "metrics",
                    for (name, value) in rest {
                        div { class: "metric",
                            span { class: "mname", "{name}" }
                            span { class: "mval", "{value}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn LivePage(snapshot: Option<Snapshot>, filter: Option<Generation>) -> Element {
    let Some(snap) = snapshot else {
        return rsx! { p { class: "empty", "Waiting for the first measurement..." } };
    };
    let keep = move |c: &&CellType| filter.is_none() || c.generation() == filter;
    let serving: Vec<CellType> = snap.cells.serving_cells().filter(keep).cloned().collect();
    let neighbours: Vec<CellType> = snap
        .cells
        .neighboring_cell_list
        .iter()
        .filter(keep)
        .cloned()
        .collect();
    let loc = snap.location.clone();
    rsx! {
        if let Some(l) = loc {
            div { class: "gps",
                span { "{l.latitude:.5}, {l.longitude:.5}" }
                if let Some(v) = l.speed_kmh() { span { "{v:.0} km/h" } }
                if let Some(a) = l.accuracy { span { "±{a:.0} m" } }
            }
        } else {
            div { class: "gps none", "No GPS fix yet" }
        }
        h2 { "Serving" }
        if serving.is_empty() { p { class: "empty", "No serving cell for this filter." } }
        for c in serving { CellCard { cell: c, big: true } }
        h2 { "Neighbours ({neighbours.len()})" }
        for c in neighbours { CellCard { cell: c, big: false } }
    }
}

#[component]
pub fn RouteMap(samples: Vec<Snapshot>) -> Element {
    let points: Vec<(f64, f64, &'static str)> = samples
        .iter()
        .filter_map(|s| {
            let l = s.location.as_ref()?;
            let q = s
                .cells
                .serving()
                .and_then(|c| c.quality())
                .map(|q| q.css_class())
                .unwrap_or("none");
            Some((l.longitude, l.latitude, q))
        })
        .collect();
    if points.len() < 2 {
        return rsx! { p { class: "empty", "Start recording and move: the GPS track is drawn here, coloured by signal quality." } };
    }
    let (min_x, max_x) = points
        .iter()
        .fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0)));
    let (min_y, max_y) = points
        .iter()
        .fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
    let span = (max_x - min_x).max(max_y - min_y).max(1e-6);
    let (w, h, pad) = (340.0, 340.0, 16.0);
    let scale = (w - 2.0 * pad) / span;
    let project = |x: f64, y: f64| (pad + (x - min_x) * scale, h - pad - (y - min_y) * scale);
    let line: String = points
        .iter()
        .map(|p| {
            let (x, y) = project(p.0, p.1);
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let dots: Vec<(String, String, &'static str)> = points
        .iter()
        .map(|p| {
            let (x, y) = project(p.0, p.1);
            (format!("{x:.1}"), format!("{y:.1}"), p.2)
        })
        .collect();
    rsx! {
        svg { class: "route", view_box: "0 0 340 340",
            polyline { points: "{line}", class: "track" }
            for (x, y, q) in dots {
                circle { cx: "{x}", cy: "{y}", r: "4", class: "pt {q}" }
            }
        }
        div { class: "legend",
            for (label, class) in [("Excellent", "excellent"), ("Good", "good"), ("Fair", "fair"), ("Poor", "poor"), ("Very poor", "very-poor")] {
                span { class: "legend-item", i { class: "dot {class}" } "{label}" }
            }
        }
    }
}

#[component]
pub fn StatsPage(samples: Vec<Snapshot>) -> Element {
    let rows = session::stats(&samples);
    if rows.is_empty() {
        return rsx! { p { class: "empty", "No recorded samples yet." } };
    }
    rsx! {
        table { class: "stats",
            thead { tr { th { "Gen" } th { "Samples" } th { "Min" } th { "Mean" } th { "Max" } } }
            tbody {
                for r in rows {
                    tr {
                        td { "{r.generation.label()}" }
                        td { "{r.samples}" }
                        td { "{num(r.min)}" }
                        td { "{num(r.mean)}" }
                        td { "{num(r.max)}" }
                    }
                }
            }
        }
        p { class: "hint", "Power of the serving cells in dBm (RSRP, SS-RSRP, RSCP or RSSI depending on the technology)." }
    }
}

#[component]
pub fn ExportPage(samples: Signal<Vec<Snapshot>>, cell: CellInfo) -> Element {
    let mut message = use_signal(|| None::<String>);
    let count = samples.read().len();
    let save = {
        let cell = cell.clone();
        move |_| {
            let csv = session::to_csv(&samples.read());
            let name = format!("drive-test-{}.csv", dioxus_cell_info_ts(&samples.read()));
            message.set(Some(match cell.export_file(&name, &csv) {
                Ok(path) => format!("Saved: {path}"),
                Err(e) => format!("Export failed: {e}"),
            }));
        }
    };
    let share = {
        let cell = cell.clone();
        move |_| {
            let csv = session::to_csv(&samples.read());
            if let Err(e) = cell.share_text("Drive test", &csv) {
                message.set(Some(format!("Share failed: {e}")));
            }
        }
    };
    rsx! {
        p { "{count} recorded samples." }
        div { class: "actions",
            button { disabled: count == 0, onclick: save, "Save CSV" }
            button { disabled: count == 0, onclick: share, "Share CSV" }
            button { class: "danger", disabled: count == 0, onclick: move |_| samples.write().clear(), "Clear" }
        }
        if let Some(m) = message.read().clone() { p { class: "hint", "{m}" } }
        p { class: "hint", "Files are written to the app's external files folder (Android/data/<app>/files/drive-tests)." }
    }
}

fn dioxus_cell_info_ts(samples: &[Snapshot]) -> i64 {
    samples.first().map(|s| s.timestamp).unwrap_or(0)
}
