use crate::reaction::sound::types::{SavedTimeSettings};
use crate::reaction::types::{BaseTimerContext};

pub fn save_time_settings(user_id: &str, scope: &str, base_ctx: &BaseTimerContext) {
    let key = format!("neuro_sport_time_{}_{}", user_id, scope);
    let data = SavedTimeSettings::from(base_ctx);

    if let Ok(json) = serde_json::to_string(&data) {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                let _ = storage.set_item(&key, &json);
            }
        }
    }
}

pub fn load_time_settings(user_id: &str, scope: &str) -> Option<SavedTimeSettings> {
    let key = format!("neuro_sport_time_{}_{}", user_id, scope);
    let window = web_sys::window()?;
    let storage = window.local_storage().ok()??;
    let json = storage.get_item(&key).ok()??;
    serde_json::from_str(&json).ok()
}