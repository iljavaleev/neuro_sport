use std::sync::OnceLock;
use std::path::PathBuf;
use tauri::{AppHandle,path::BaseDirectory, Manager};

pub static RESOURCE_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn init_resource_dir(app: &AppHandle) {
    if let Ok(dir) = app.path().resolve("", BaseDirectory::Resource) {
        let _ = RESOURCE_DIR.set(dir);
    }
}

pub fn get_random_delay_20(delay: f64) -> f64{
    let range = delay * 0.2;
    delay + rand::random_range(-range..range)
}


pub fn calculate_clean_avg_ms(raw_samples_ms: &[u64]) -> Option<u64> {
    if raw_samples_ms.is_empty() {
        return None;
    }

    let mut sorted = raw_samples_ms.to_vec();
    sorted.sort_unstable();

    if sorted.len() < 4 {
        return Some(sorted[sorted.len() / 2]);
    }

    let median = sorted[sorted.len() / 2] as f64;

    let mut abs_devs: Vec<f64> = sorted
        .iter()
        .map(|&x| (x as f64 - median).abs())
        .collect();
    abs_devs.sort_by(|a, b| a.total_cmp(b));

    let mad = abs_devs[abs_devs.len() / 2];

    let sigma = (1.4826 * mad).max(median * 0.15);

    let min_allowed = (median - 2.0 * sigma).max(150.0) as u64;
    let max_allowed = (median + 2.0 * sigma) as u64;

    let filtered: Vec<u64> = sorted
        .into_iter()
        .filter(|&ms| ms >= min_allowed && ms <= max_allowed)
        .collect();

    if filtered.is_empty() {
        return Some(median as u64);
    }

    let sum: u64 = filtered.iter().sum();
    Some(sum / filtered.len() as u64)
}
