use std::sync::mpsc::{SyncSender, Receiver};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serialport::SerialPort;
use tauri::{AppHandle, Emitter};

use crate::mock_egm::{self, MockEgmState};
use crate::sas_protocol::SasException;
use crate::state::WorkerMode;

// ---------------------------------------------------------------------------
// Commands sent from Tauri commands → worker thread
// ---------------------------------------------------------------------------

#[derive(Debug)]
pub enum WorkerCommand {
    Stop,
    SendLongPoll { poll_id: u8 },
    ChangeSasAddress { addr: u8 },
}

// ---------------------------------------------------------------------------
// Event payloads emitted to the frontend
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollCyclePayload {
    pub tx_bytes: Vec<u8>,
    pub rx_bytes: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExceptionPayload {
    pub exception: u8,
    pub description: String,
    pub tx_bytes: Vec<u8>,
    pub rx_bytes: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeterUpdatePayload {
    pub coin_in: u64,
    pub coin_out: u64,
    pub jackpot_total: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusChangePayload {
    pub status: String,
    pub message: String,
}

// ---------------------------------------------------------------------------
// Worker entry point
// ---------------------------------------------------------------------------

pub fn spawn_worker(
    app_handle: AppHandle,
    mode: WorkerMode,
    address: u8,
    port_name: Option<String>,
) -> SyncSender<WorkerCommand> {
    let (tx, rx) = std::sync::mpsc::sync_channel::<WorkerCommand>(32);

    std::thread::spawn(move || {
        run_worker(rx, app_handle, mode, address, port_name);
    });

    tx
}

fn run_worker(
    rx: Receiver<WorkerCommand>,
    app_handle: AppHandle,
    mode: WorkerMode,
    address: u8,
    port_name: Option<String>,
) {
    log::info!("SAS worker started (mode={mode:?}, address=0x{address:02X})");

    let _ = app_handle.emit(
        "egm://status-change",
        StatusChangePayload {
            status: "polling".into(),
            message: format!("Polling started (mode={mode:?}, addr=0x{address:02X})"),
        },
    );

    let poll_interval = Duration::from_millis(40);
    let done_handle = app_handle.clone();

    match mode {
        WorkerMode::Mock => run_mock_loop(rx, app_handle, address, poll_interval),
        WorkerMode::Live => {
            let name = match port_name {
                Some(n) => n,
                None => {
                    emit_error(&done_handle, "Live mode requires a port name.");
                    return;
                }
            };
            match open_serial_port(&name) {
                Ok(port) => run_live_loop(rx, app_handle, address, poll_interval, port),
                Err(e) => emit_error(&done_handle, &format!("Failed to open {name}: {e}")),
            }
        }
    }

    let _ = done_handle.emit(
        "egm://status-change",
        StatusChangePayload {
            status: "stopped".into(),
            message: "Polling stopped.".into(),
        },
    );
}

// ---------------------------------------------------------------------------
// Mock loop
// ---------------------------------------------------------------------------

fn run_mock_loop(
    rx: Receiver<WorkerCommand>,
    app_handle: AppHandle,
    mut address: u8,
    poll_interval: Duration,
) {
    let mut mock_state = MockEgmState::default();

    loop {
        if process_commands(&rx, &mut address) == LoopControl::Stop {
            break;
        }

        let response = mock_egm::tick(&mut mock_state, address);

        let _ = app_handle.emit("egm://poll-cycle", PollCyclePayload {
            tx_bytes: response.tx_bytes.clone(),
            rx_bytes: response.rx_bytes.clone(),
        });

        let ex = SasException::from_byte(response.exception);
        if ex != SasException::SlaveAck && ex != SasException::NoActivity {
            let _ = app_handle.emit("egm://exception", ExceptionPayload {
                exception: response.exception,
                description: response.description.to_string(),
                tx_bytes: response.tx_bytes,
                rx_bytes: response.rx_bytes,
            });
        }

        if let Some(delta) = response.meter_delta {
            let _ = app_handle.emit("egm://meter-update", MeterUpdatePayload {
                coin_in: delta.coin_in,
                coin_out: delta.coin_out,
                jackpot_total: delta.jackpot_total,
            });
        }

        std::thread::sleep(poll_interval);
    }
}

// ---------------------------------------------------------------------------
// Live serial loop
// ---------------------------------------------------------------------------

fn open_serial_port(name: &str) -> Result<Box<dyn SerialPort>, serialport::Error> {
    serialport::new(name, 19_200)
        .data_bits(serialport::DataBits::Eight)
        .parity(serialport::Parity::None)
        .stop_bits(serialport::StopBits::One)
        .timeout(Duration::from_millis(100))
        .open()
}

fn run_live_loop(
    rx: Receiver<WorkerCommand>,
    app_handle: AppHandle,
    mut address: u8,
    poll_interval: Duration,
    mut port: Box<dyn SerialPort>,
) {
    log::info!("Live serial loop on {}", port.name().unwrap_or_default());

    loop {
        if process_commands(&rx, &mut address) == LoopControl::Stop {
            break;
        }

        // General Poll: send the address byte.
        // On real hardware we'd switch to Mark parity for the 9-bit wakeup.
        // For virtual COM pairs the parity byte is not checked by the peer.
        let tx_bytes = vec![address];
        if let Err(e) = port.write_all(&tx_bytes) {
            emit_error(&app_handle, &format!("Serial write error: {e}"));
            break;
        }

        // Read one exception byte back from the EGM (or peer).
        let mut buf = [0u8; 1];
        let rx_bytes: Vec<u8> = match port.read(&mut buf) {
            Ok(1) => buf[..1].to_vec(),
            _ => {
                let _ = app_handle.emit(
                    "egm://serial-timeout",
                    serde_json::json!({ "message": format!("No response from 0x{address:02X}") }),
                );
                std::thread::sleep(poll_interval);
                continue;
            }
        };

        let exception_byte = rx_bytes[0];

        let _ = app_handle.emit("egm://poll-cycle", PollCyclePayload {
            tx_bytes: tx_bytes.clone(),
            rx_bytes: rx_bytes.clone(),
        });

        let ex = SasException::from_byte(exception_byte);
        if ex != SasException::SlaveAck && ex != SasException::NoActivity {
            let _ = app_handle.emit("egm://exception", ExceptionPayload {
                exception: exception_byte,
                description: ex.description().to_string(),
                tx_bytes,
                rx_bytes,
            });
        }

        std::thread::sleep(poll_interval);
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

#[derive(PartialEq)]
enum LoopControl { Continue, Stop }

fn process_commands(rx: &Receiver<WorkerCommand>, address: &mut u8) -> LoopControl {
    loop {
        match rx.try_recv() {
            Ok(WorkerCommand::Stop) => return LoopControl::Stop,
            Ok(WorkerCommand::ChangeSasAddress { addr }) => {
                log::info!("SAS address → 0x{addr:02X}");
                *address = addr;
            }
            Ok(WorkerCommand::SendLongPoll { poll_id }) => {
                log::info!("Long poll queued: 0x{poll_id:02X} (not yet built)");
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => return LoopControl::Continue,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => return LoopControl::Stop,
        }
    }
}

fn emit_error(app_handle: &AppHandle, msg: &str) {
    log::error!("{msg}");
    let _ = app_handle.emit(
        "egm://status-change",
        StatusChangePayload { status: "error".into(), message: msg.to_string() },
    );
}
