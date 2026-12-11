//! Drive-test app: records serving / neighbouring cells of every technology
//! together with the GPS track, then exports the session as CSV.

mod session;
mod ui;

use dioxus::prelude::*;
use dioxus_cell_info::{use_cell_info, CellInfoConfig, Generation, Snapshot};
use ui::*;

const CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Live,
    Route,
    Stats,
    Export,
}

impl Tab {
    const ALL: [(Tab, &'static str); 4] = [
        (Tab::Live, "Live"),
        (Tab::Route, "Route"),
        (Tab::Stats, "Stats"),
        (Tab::Export, "Export"),
    ];
}

#[component]
fn App() -> Element {
    let cell = use_cell_info(CellInfoConfig::default());
    let mut tab = use_signal(|| Tab::Live);
    let filter = use_signal(|| None::<Generation>);
    let recording = use_signal(|| false);
    let mut samples = use_signal(Vec::<Snapshot>::new);

    // One stored sample per poll while recording (dedupe on the timestamp).
    use_effect(move || {
        let _ = cell.polls();
        if !*recording.peek() {
            return;
        }
        if let Some(snap) = cell.snapshot() {
            let mut list = samples.write();
            if list.last().map(|s| s.timestamp) != Some(snap.timestamp) {
                list.push(snap);
            }
        }
    });

    let snap = cell.snapshot();
    let current = *tab.read();

    rsx! {
        document::Stylesheet { href: CSS }
        main { class: "app",
            StatusBar {
                snapshot: snap.clone(),
                error: cell.error(),
                permissions: cell.permissions(),
                running: cell.is_running(),
                on_request: move |_| cell.request_permissions(),
                on_toggle: move |_| cell.toggle(),
            }
            RecordBar { recording, count: samples.read().len() }
            nav { class: "tabs",
                for (t, label) in Tab::ALL {
                    button {
                        class: if t == current { "tab active" } else { "tab" },
                        onclick: move |_| tab.set(t),
                        "{label}"
                    }
                }
            }
            section { class: "page",
                match current {
                    Tab::Live => rsx! {
                        GenerationFilter { selected: filter }
                        LivePage { snapshot: snap.clone(), filter: *filter.read() }
                    },
                    Tab::Route => rsx! { RouteMap { samples: samples.read().clone() } },
                    Tab::Stats => rsx! { StatsPage { samples: samples.read().clone() } },
                    Tab::Export => rsx! { ExportPage { samples, cell: cell.client() } },
                }
            }
        }
    }
}
