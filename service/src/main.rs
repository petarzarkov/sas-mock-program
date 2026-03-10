// Prevents a terminal window from appearing on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod mock_egm;
mod sas_protocol;
mod serial_worker;
mod state;

use state::AppState;

fn main() {
    env_logger::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            commands::start_polling,
            commands::stop_polling,
            commands::send_long_poll,
            commands::change_sas_address,
            commands::set_worker_mode,
            commands::set_port_name,
            commands::list_ports,
            commands::get_egm_state,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
