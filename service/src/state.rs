use std::sync::Mutex;
use serde::{Deserialize, Serialize};

use crate::serial_worker::WorkerCommand;

/// Operating mode of the SAS worker.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum WorkerMode {
    /// Simulate EGM responses without hardware (default for POC).
    Mock,
    /// Communicate with a real EGM over a serial port (Phase 4).
    Live,
}

impl Default for WorkerMode {
    fn default() -> Self {
        WorkerMode::Mock
    }
}

/// Snapshot of EGM state – serialized and sent to the frontend on request.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EgmState {
    /// SAS address byte (0–127; 0 = broadcast).
    pub address: u8,
    pub is_polling: bool,
    pub mode: WorkerMode,
    /// Accounting meters (in credits).
    pub coin_in: u64,
    pub coin_out: u64,
    pub jackpot_total: u64,
    /// Last received exception byte, if any.
    pub last_exception: Option<u8>,
    /// Human-readable description of the last exception.
    pub last_exception_desc: Option<String>,
    /// Serial port name to use in Live mode (e.g. "/dev/ttyS0", "COM1").
    pub port_name: Option<String>,
}

impl Default for EgmState {
    fn default() -> Self {
        Self {
            address: 0x01,
            is_polling: false,
            mode: WorkerMode::Mock,
            coin_in: 0,
            coin_out: 0,
            jackpot_total: 0,
            last_exception: None,
            last_exception_desc: None,
            port_name: None,
        }
    }
}

/// Top-level application state managed by Tauri.
///
/// Access it in commands via `state: tauri::State<'_, AppState>`.
pub struct AppState {
    /// Shared EGM state, guarded by a mutex for cross-thread safety.
    pub egm: Mutex<EgmState>,
    /// Channel sender to the active worker thread, if polling is running.
    pub worker_tx: Mutex<Option<std::sync::mpsc::SyncSender<WorkerCommand>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            egm: Mutex::new(EgmState::default()),
            worker_tx: Mutex::new(None),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
