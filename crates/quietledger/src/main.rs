#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod updates;

use std::sync::Mutex;

use commands::{AppState, Session};
use tauri::{AppHandle, Manager};

const MAIN_WINDOW: &str = "main";
/// Older app IDs, newest first. Their ledgers are copied to the new folder on first start.
/// com.thecaptaindumbass.quietledger was only in unreleased 1.2.0 test builds.
const CAPTAIN_ID: &str = "com.thecaptaindumbass.quietledger";
const ORIGINAL_ID: &str = "dev.quietwire.quietledger";
const LEGACY_IDS: [&str; 2] = [CAPTAIN_ID, ORIGINAL_ID];

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let new_dir = app.path().app_data_dir()?;
            let data_dir = app.path().data_dir()?;
            let old_dirs = LEGACY_IDS.map(|id| data_dir.join(id));
            // If the copy fails, keep using the old folder so no data goes missing.
            let (dir, migration_error) = commands::choose_data_dir(&new_dir, &old_dirs);
            if let Some(e) = migration_error {
                eprintln!("quietledger: {e}");
            }
            std::fs::create_dir_all(&dir)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))?;
            }
            updates::start_timer(dir.clone());
            app.manage(AppState { dir, session: Mutex::new(Session::Locked), pending: Mutex::new(None), picked: Mutex::default(), attempts: Mutex::default(), rotation: Mutex::default(), keys_dropped: Mutex::default() });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::auth_status,
            commands::create_ledger,
            commands::unlock,
            commands::unlock_with_key,
            commands::unlock_with_recovery,
            commands::reset_passphrase,
            commands::security_keys,
            commands::add_security_key,
            commands::remove_security_key,
            commands::keep_security_key,
            commands::finish_rotation,
            commands::cancel_rotation,
            commands::dev_unlock,
            commands::verify_code,
            commands::lock,
            commands::snapshot,
            commands::save_debt,
            commands::delete_debt,
            commands::save_expense,
            commands::delete_expense,
            commands::save_income,
            commands::delete_income,
            commands::save_savings,
            commands::delete_savings,
            commands::save_metal_lot,
            commands::delete_metal_lot,
            commands::set_spot_price,
            commands::clear_spot_price,
            commands::delete_holdings_account,
            commands::pick_backup,
            commands::pick_server_key,
            commands::open_backup,
            commands::commit_restore,
            commands::export_backup,
            commands::pick_fidelity,
            commands::commit_fidelity,
            commands::totp_begin,
            commands::totp_enable,
            commands::totp_disable,
            commands::recovery_regenerate,
            commands::change_passphrase,
            commands::copy_recovery_codes,
            commands::open_latest_release,
            commands::open_source_page,
            commands::open_website,
            commands::save_recovery_codes,
            commands::set_online_prices,
            commands::refresh_metal_prices,
            commands::refresh_holding_prices,
            commands::get_update_state,
            commands::get_update_consent,
            commands::set_update_consent,
            commands::check_updates_now,
            commands::get_update_check_interval,
            commands::set_update_check_interval,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start QuietLedger");
}
