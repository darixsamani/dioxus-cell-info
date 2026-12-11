//! [`CellsResponse`]: everything `getAllCellInfo()` reported at one instant.

use super::cell_data::CellData;
use super::cell_type::CellType;
use super::common::{CellKind, ConnectionStatus, Generation};
use serde::{Deserialize, Serialize};

/// Result of [`CellInfo::get_cell_info`](crate::CellInfo::get_cell_info).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CellsResponse {
    /// Unix time (ms) at which the snapshot was taken.
    pub timestamp: i64,
    /// Visible cells the device is not connected to.
    pub neighboring_cell_list: Vec<CellType>,
    /// Serving cells.
    pub primary_cell_list: Vec<CellType>,
    /// Secondary serving cells (carrier aggregation, NR leg of EN-DC / NSA).
    /// *New compared with the Flutter plugin.*
    pub secondary_cell_list: Vec<CellType>,
    /// Flat records of the serving and secondary cells.
    pub cell_data_list: Vec<CellData>,
}

impl CellsResponse {
    /// Resolves bands and derived identifiers of every cell, and builds
    /// `cell_data_list` when the native side did not provide it.
    pub fn normalize(&mut self, now_ms: i64) {
        if self.timestamp == 0 {
            self.timestamp = now_ms;
        }
        for cell in self
            .primary_cell_list
            .iter_mut()
            .chain(self.secondary_cell_list.iter_mut())
            .chain(self.neighboring_cell_list.iter_mut())
        {
            cell.resolve();
        }
        if self.cell_data_list.is_empty() {
            let ts = self.timestamp;
            self.cell_data_list = self
                .primary_cell_list
                .iter()
                .chain(self.secondary_cell_list.iter())
                .map(|c| CellData::from_cell(c, ts))
                .collect();
        }
    }

    /// Serving cells first, then secondary serving cells, then neighbours.
    pub fn all_cells(&self) -> impl Iterator<Item = &CellType> {
        self.primary_cell_list
            .iter()
            .chain(self.secondary_cell_list.iter())
            .chain(self.neighboring_cell_list.iter())
    }

    /// Cells that carry traffic for the device (primary + secondary).
    pub fn serving_cells(&self) -> impl Iterator<Item = &CellType> {
        self.primary_cell_list
            .iter()
            .chain(self.secondary_cell_list.iter())
    }

    /// The best serving cell: the first primary one, falling back to a secondary one.
    pub fn serving(&self) -> Option<&CellType> {
        self.primary_cell_list
            .first()
            .or_else(|| self.secondary_cell_list.first())
    }

    /// All cells (serving and neighbours) of one technology.
    pub fn cells_of_kind(&self, kind: CellKind) -> impl Iterator<Item = &CellType> {
        self.all_cells().filter(move |c| c.kind() == kind)
    }

    /// All cells (serving and neighbours) of one generation.
    pub fn cells_of_generation(&self, generation: Generation) -> impl Iterator<Item = &CellType> {
        self.all_cells()
            .filter(move |c| c.generation() == Some(generation))
    }

    /// Highest generation among the serving cells: `5G` for an NSA connection.
    pub fn serving_generation(&self) -> Option<Generation> {
        self.serving_cells().filter_map(CellType::generation).max()
    }

    /// `true` when an NR cell is attached next to an LTE one (EN-DC / NSA).
    pub fn is_nsa(&self) -> bool {
        let lte = self.serving_cells().any(|c| c.kind() == CellKind::Lte);
        let nr = self.serving_cells().any(|c| {
            c.kind() == CellKind::Nr && c.connection_status() == Some(ConnectionStatus::Secondary)
        });
        lte && nr
    }
}
