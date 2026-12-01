// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
pub mod commands;
pub mod state;
pub mod types;
pub mod utils;
pub mod user_exercise;

use tauri::Manager;
use state::AppState;
use utils::init_resource_dir;

use log::{info, error};

use commands::{ 
    play_sound, 
    start_play_sound_round, 
    abort_play_sound_round, 
    pause_play_sound_round, 
    resume_play_sound_round, 
    create_user, 
    check_user_exists,
    request_password_reset_otp, 
    verify_password_reset_otp,
    update_user_password,
    check_user_password,
    verify_user_token,
};

use user_exercise::{
    get_user_exercises,
    add_user_exercise,
    delete_user_exercise
};


#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_log::Builder::default().build())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            play_sound, 
            start_play_sound_round, 
            abort_play_sound_round, 
            pause_play_sound_round,
            resume_play_sound_round,
            create_user,
            check_user_exists,
            request_password_reset_otp, 
            verify_password_reset_otp,
            update_user_password,
            check_user_password,
            verify_user_token,
            get_user_exercises,
            add_user_exercise,
            delete_user_exercise

        ])
        .setup(|app| {
            init_resource_dir(app.handle());
            let app_data_dir = app.path().app_data_dir()
                .expect("Failed to resolve local app data directory");
            
            std::fs::create_dir_all(&app_data_dir)
                .expect("Failed to create app data directory container");

            let db_path = app_data_dir.join("agility_timer.db");
            error!("{}", db_path.display());
            let state = tauri::async_runtime::block_on(async {
                AppState::new(db_path)
                    .await
                    .expect("Failed to initialize database")
            });

            app.manage(state);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
