//! Dioxus hooks: a polling loop that exposes the measurements as signals.

use crate::error::{Error, Result};
use crate::models::{LocationOptions, PermissionStatus, Snapshot};
use crate::plugin::CellInfo;
use dioxus::prelude::*;
use std::time::Duration;

/// Options of [`use_cell_info`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CellInfoConfig {
    /// Delay between two measurements. Android throttles cell refreshes, going
    /// below one second rarely brings new data.
    pub interval: Duration,
    /// Start measuring as soon as the component mounts.
    pub auto_start: bool,
    /// Also run GPS / network location updates.
    pub track_location: bool,
    /// Location update options.
    pub location: LocationOptions,
    /// Show the system permission dialog on the first poll if needed.
    pub request_permissions: bool,
}

impl Default for CellInfoConfig {
    fn default() -> Self {
        Self {
            interval: Duration::from_secs(1),
            auto_start: true,
            track_location: true,
            location: LocationOptions::default(),
            request_permissions: true,
        }
    }
}

/// `Copy` handle returned by [`use_cell_info`]. Reading a getter inside a
/// component subscribes it to the corresponding signal.
#[derive(Clone, Copy)]
pub struct CellInfoHandle {
    client: Signal<CellInfo>,
    snapshot: Signal<Option<Snapshot>>,
    permissions: Signal<PermissionStatus>,
    error: Signal<Option<String>>,
    running: Signal<bool>,
    polls: Signal<u64>,
}

impl CellInfoHandle {
    /// Latest measurement (`None` until the first poll succeeds).
    pub fn snapshot(&self) -> Option<Snapshot> {
        self.snapshot.read().clone()
    }

    /// Latest known permission state.
    pub fn permissions(&self) -> PermissionStatus {
        *self.permissions.read()
    }

    /// Message of the last failed poll, cleared by the next success.
    pub fn error(&self) -> Option<String> {
        self.error.read().clone()
    }

    /// `true` while the polling loop is measuring.
    pub fn is_running(&self) -> bool {
        *self.running.read()
    }

    /// Number of successful polls since the component mounted.
    pub fn polls(&self) -> u64 {
        *self.polls.read()
    }

    /// The underlying client, for the calls the hook does not wrap.
    pub fn client(&self) -> CellInfo {
        self.client.peek().clone()
    }

    /// Resumes measuring.
    pub fn start(&self) {
        let mut running = self.running;
        running.set(true);
    }

    /// Pauses measuring (location updates are stopped too).
    pub fn stop(&self) {
        let mut running = self.running;
        running.set(false);
    }

    /// Switches between [`start`](Self::start) and [`stop`](Self::stop).
    pub fn toggle(&self) {
        if self.is_running() {
            self.stop();
        } else {
            self.start();
        }
    }

    /// Shows the system permission dialog.
    pub fn request_permissions(&self) {
        let _ = self.client().request_permissions();
    }
}

/// Runs a blocking native call off the UI thread when a Tokio runtime exists.
async fn blocking<R: Send + 'static>(f: impl FnOnce() -> Result<R> + Send + 'static) -> Result<R> {
    match tokio::runtime::Handle::try_current() {
        Ok(handle) => handle
            .spawn_blocking(f)
            .await
            .map_err(|e| Error::Bridge(format!("native task failed: {e}")))?,
        Err(_) => f(),
    }
}

fn set_if_changed<T: PartialEq + 'static>(signal: &mut Signal<T>, value: T) {
    if *signal.peek() != value {
        signal.set(value);
    }
}

/// Polls the telephony stack and exposes the results as signals.
///
/// ```ignore
/// let cell = use_cell_info(CellInfoConfig::default());
/// if let Some(snap) = cell.snapshot() {
///     // snap.cells.serving(), snap.location, snap.service ...
/// }
/// ```
pub fn use_cell_info(config: CellInfoConfig) -> CellInfoHandle {
    let cell = use_hook(CellInfo::new);
    let client = use_signal({
        let cell = cell.clone();
        move || cell
    });
    let mut snapshot = use_signal(|| None::<Snapshot>);
    let mut permissions = use_signal(PermissionStatus::default);
    let mut error = use_signal(|| None::<String>);
    let running = use_signal(move || config.auto_start);
    let mut polls = use_signal(|| 0u64);

    // Stop GPS updates when the component goes away.
    use_drop({
        let cell = client.peek().clone();
        move || {
            let _ = cell.stop_location_updates();
        }
    });

    use_future(move || async move {
        let cell = client.peek().clone();
        let mut asked = false;
        let mut location_on = false;
        loop {
            if *running.peek() {
                let c = cell.clone();
                match blocking(move || c.check_permissions()).await {
                    Err(e) => set_if_changed(&mut error, Some(e.to_string())),
                    Ok(perms) => {
                        set_if_changed(&mut permissions, perms);
                        if !perms.can_read_cells() {
                            if config.request_permissions && !asked {
                                asked = true;
                                let c = cell.clone();
                                let _ = blocking(move || c.request_permissions()).await;
                            }
                            set_if_changed(
                                &mut error,
                                Some("Location and phone permissions are required".to_string()),
                            );
                        } else {
                            if config.track_location && !location_on {
                                let c = cell.clone();
                                let opts = config.location;
                                location_on = blocking(move || c.start_location_updates(opts))
                                    .await
                                    .is_ok();
                            }
                            let c = cell.clone();
                            match blocking(move || c.get_snapshot()).await {
                                Ok(s) => {
                                    snapshot.set(Some(s));
                                    set_if_changed(&mut error, None);
                                    polls += 1;
                                }
                                Err(e) => set_if_changed(&mut error, Some(e.to_string())),
                            }
                        }
                    }
                }
            } else if location_on {
                let c = cell.clone();
                let _ = blocking(move || c.stop_location_updates()).await;
                location_on = false;
            }
            tokio::time::sleep(config.interval).await;
        }
    });

    CellInfoHandle {
        client,
        snapshot,
        permissions,
        error,
        running,
        polls,
    }
}
