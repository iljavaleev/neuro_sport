use std::convert::TryFrom;
use std::io::Cursor;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time;

use log::{error, info};
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_fs::FsExt;

use crate::state::AppState;
use crate::types::{BackendSignal, UserOptions};
use crate::utils::{get_random_delay_20, RESOURCE_DIR, calculate_clean_avg_ms};
use rodio::{Decoder};


pub fn load_sound_from_resources(app: &AppHandle, file_path: &str) -> Result<Vec<u8>, String> {
    let base_dir = RESOURCE_DIR
        .get()
        .ok_or_else(|| "Resource directory is not initialized".to_string())?;

    let full_path = base_dir.join(file_path);

    app.fs()
        .read(full_path)
        .map_err(|e| format!("Sound load error ({file_path}): {e}"))
}

#[tauri::command]
pub async fn play_sound(app: AppHandle, file_path: String) -> Result<(), String> {
    let bytes = load_sound_from_resources(&app, &file_path)?;

    let handle = rodio::DeviceSinkBuilder::open_default_sink().map_err(|e| {
        error!("Failed to open audio sink: {e}");
        format!("Audio device error: {e}")
    })?;

    let player = rodio::Player::connect_new(&handle.mixer());
    let cursor = Cursor::new(bytes);

    if let Ok(source) = Decoder::try_from(cursor) {
        player.append(source);
        player.sleep_until_end();
        Ok(())
    } else {
        error!("Error decoding embedded audio: {}", file_path);
        Err("Error decoding audio".to_string())
    }
}


struct AudioBank {
    targets: Vec<Arc<[u8]>>,
    noise: Vec<Arc<[u8]>>,
    targets_since_noise: u8,
}

impl AudioBank {
    fn load(app: &AppHandle, options: &UserOptions) -> Result<Self, String> {
        if options.sounds.is_empty() {
            let err = "Empty sound list".to_string();
            error!("{}", err);
            return Err(err);
        }

        let load_list = |paths: &[String]| -> Result<Vec<Arc<[u8]>>, String> {
            paths
                .iter()
                .map(|path| load_sound_from_resources(app, path).map(Arc::from))
                .collect()
        };

        Ok(Self {
            targets: load_list(&options.sounds)?,
            noise: load_list(&options.noise_sounds)?,
            targets_since_noise: 0,
        })
    }

    fn next_stimulus(&mut self) -> Result<(Decoder<Cursor<Arc<[u8]>>>, Option<usize>), String> {
        let play_noise = !self.noise.is_empty()
            && self.targets_since_noise >= 2
            && rand::random_bool(0.35);

        let (bytes, target_idx) = if play_noise {
            self.targets_since_noise = 0;
            let idx = rand::random_range(0..self.noise.len());
            (self.noise[idx].clone(), None)
        } else {
            self.targets_since_noise = self.targets_since_noise.saturating_add(1);
            let idx = rand::random_range(0..self.targets.len());
            (self.targets[idx].clone(), Some(idx))
        };

        let source = Decoder::new(Cursor::new(bytes)).map_err(|e| {
            error!("Error decoding audio: {e}");
            format!("Error decoding audio: {e}")
        })?;

        Ok((source, target_idx))
    }
}


fn is_aborted(state: &AppState, my_round_id: u64) -> bool {
    let global_id = *state.control.current_round_id.lock().unwrap();
    let is_running = state.control.is_running.lock().unwrap().load(Ordering::Relaxed);
    !is_running || global_id != my_round_id
}

fn wait_if_paused(state: &AppState) -> bool {
    let mut is_stopped = state.control.is_stopped.lock().unwrap();
    if !is_stopped.load(Ordering::Relaxed) {
        return false;
    }

    info!("Timer paused");
    while is_stopped.load(Ordering::Relaxed) {
        is_stopped = state.control.condvar.wait(is_stopped).unwrap();
    }
    true
}

async fn wait_delay(state: &AppState, my_round_id: u64, duration: time::Duration) -> bool {
    let mut accumulated = time::Duration::ZERO;
    let mut last_tick = time::Instant::now();
    let mut ticker = tokio::time::interval(time::Duration::from_millis(50));

    loop {
        ticker.tick().await;

        if is_aborted(state, my_round_id) {
            return false;
        }

        if wait_if_paused(state) {
            last_tick = time::Instant::now();
            continue;
        }

        accumulated += last_tick.elapsed();
        last_tick = time::Instant::now();

        if accumulated >= duration {
            return true;
        }
    }
}



#[tauri::command]
pub async fn start_play_sound_round(
    app: AppHandle,
    state: State<'_, AppState>,
    options: UserOptions,
) -> Result<(), String> {
    let my_round_id = {
        let is_running = state.control.is_running.lock().unwrap();
        let is_stopped = state.control.is_stopped.lock().unwrap();
        let mut round_id_guard = state.control.current_round_id.lock().unwrap();

        is_running.store(true, Ordering::Relaxed);
        is_stopped.store(false, Ordering::Relaxed);

        *round_id_guard += 1;
        *round_id_guard
    };

    let hndl = rodio::DeviceSinkBuilder::open_default_sink().map_err(|e| {
        error!("Failed to open audio sink: {e}");
        format!("Audio device error: {e}")
    })?;

    let player = rodio::Player::connect_new(&hndl.mixer());
    player.set_volume(options.volume.clamp(0.05, 1.2));

    let mut bank = AudioBank::load(&app, &options)?;
    tokio::time::sleep(time::Duration::from_secs_f64(0.5)).await;

    let mut reaction_times_ms: Vec<u64> = Vec::new();
    loop {
        if is_aborted(&state, my_round_id) {
            player.clear();
            return Ok(());
        }

        if !options.on_touch {
            wait_if_paused(&state);
        }

        let (source, target_idx) = bank.next_stimulus()?;
        player.append(source);

        if let Some(idx) = target_idx {
            

            if options.on_touch {
                let _ = app.emit("backend-signal", BackendSignal::WaitTouch { idx });
                let t = time::Instant::now();

                state.control.is_stopped.lock().unwrap().store(true, Ordering::Relaxed);
                wait_if_paused(&state);

                if is_aborted(&state, my_round_id) {
                    player.clear();
                    return Ok(());
                }

                let elapsed_ms = t.elapsed().as_millis() as u64;
                reaction_times_ms.push(elapsed_ms);

                if let Some(avg_ms) = calculate_clean_avg_ms(&reaction_times_ms) {
                    let _ = app.emit(
                        "backend-signal",
                        BackendSignal::ReactionUpdate {
                            avg_ms,
                            count: reaction_times_ms.len(),
                        },
                    );
                }
            } else {
                let _ = app.emit("backend-signal", BackendSignal::ShowMovement { idx });
            }
        }

        let delay_secs = if options.signal_variants == Some(1) {
            get_random_delay_20(options.signal_freq)
        } else {
            options.signal_freq
        };

        if !wait_delay(&state, my_round_id, time::Duration::from_secs_f64(delay_secs)).await {
            player.clear();
            return Ok(());
        }
    }
}

#[tauri::command]
pub async fn abort_play_sound_round(state: State<'_, AppState>) -> Result<(), String> {
    state.control.is_running.lock().unwrap().store(false, Ordering::Relaxed);
    Ok(())
}

#[tauri::command]
pub async fn pause_play_sound_round(state: State<'_, AppState>) -> Result<(), String> {
    state.control.is_stopped.lock().unwrap().store(true, Ordering::Relaxed);
    Ok(())
}

#[tauri::command]
pub async fn resume_play_sound_round(state: State<'_, AppState>) -> Result<(), String> {
    state.control.is_stopped.lock().unwrap().store(false, Ordering::Relaxed);
    state.control.condvar.notify_all();
    Ok(())
}
