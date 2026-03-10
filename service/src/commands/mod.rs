use tauri::{AppHandle, State};

use crate::serial_worker::{self, WorkerCommand};
use crate::state::{AppState, EgmState, WorkerMode};

fn to_err(e: impl std::fmt::Display) -> String { e.to_string() }

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

/// Start the SAS polling loop.
#[tauri::command]
pub fn start_polling(
    state: State<'_, AppState>,
    app_handle: AppHandle,
) -> Result<(), String> {
    let mut egm = state.egm.lock().map_err(to_err)?;

    if egm.is_polling {
        return Err("Already polling.".into());
    }

    if egm.mode == WorkerMode::Live && egm.port_name.is_none() {
        return Err("Select a serial port before starting Live mode.".into());
    }

    let mode = egm.mode.clone();
    let address = egm.address;
    let port_name = egm.port_name.clone();

    let tx = serial_worker::spawn_worker(app_handle, mode, address, port_name);

    *state.worker_tx.lock().map_err(to_err)? = Some(tx);
    egm.is_polling = true;
    Ok(())
}

/// Stop the SAS polling loop.
#[tauri::command]
pub fn stop_polling(state: State<'_, AppState>) -> Result<(), String> {
    let mut egm = state.egm.lock().map_err(to_err)?;

    if !egm.is_polling { return Ok(()); }

    if let Some(tx) = state.worker_tx.lock().map_err(to_err)?.take() {
        let _ = tx.send(WorkerCommand::Stop);
    }
    egm.is_polling = false;
    Ok(())
}

/// Send a SAS long poll.
#[tauri::command]
pub fn send_long_poll(poll_id: u8, state: State<'_, AppState>) -> Result<(), String> {
    let worker_tx = state.worker_tx.lock().map_err(to_err)?;
    match worker_tx.as_ref() {
        Some(tx) => tx.send(WorkerCommand::SendLongPoll { poll_id }).map_err(to_err),
        None => Err("Not currently polling.".into()),
    }
}

/// Change the SAS address (0–127).
#[tauri::command]
pub fn change_sas_address(addr: u8, state: State<'_, AppState>) -> Result<(), String> {
    if addr > 127 { return Err(format!("SAS address must be 0–127, got {addr}")); }

    let mut egm = state.egm.lock().map_err(to_err)?;
    egm.address = addr;

    if let Some(tx) = state.worker_tx.lock().map_err(to_err)?.as_ref() {
        let _ = tx.send(WorkerCommand::ChangeSasAddress { addr });
    }
    Ok(())
}

/// Switch between Mock and Live modes (requires polling stopped).
#[tauri::command]
pub fn set_worker_mode(mode: String, state: State<'_, AppState>) -> Result<(), String> {
    let mut egm = state.egm.lock().map_err(to_err)?;
    if egm.is_polling { return Err("Stop polling before changing mode.".into()); }

    egm.mode = match mode.as_str() {
        "Mock" | "mock" => WorkerMode::Mock,
        "Live" | "live" => WorkerMode::Live,
        other => return Err(format!("Unknown mode: {other}")),
    };
    Ok(())
}

/// Set the serial port name to use in Live mode (e.g. "/dev/ttyS0").
#[tauri::command]
pub fn set_port_name(port: String, state: State<'_, AppState>) -> Result<(), String> {
    let mut egm = state.egm.lock().map_err(to_err)?;
    if egm.is_polling { return Err("Stop polling before changing port.".into()); }
    egm.port_name = if port.is_empty() { None } else { Some(port) };
    Ok(())
}

/// List available serial ports on the system.
#[tauri::command]
pub fn list_ports() -> Result<Vec<String>, String> {
    serialport::available_ports()
        .map(|ports| ports.into_iter().map(|p| p.port_name).collect())
        .map_err(to_err)
}

/// Return a snapshot of the current EGM state.
#[tauri::command]
pub fn get_egm_state(state: State<'_, AppState>) -> Result<EgmState, String> {
    state.egm.lock().map(|e| e.clone()).map_err(to_err)
}
