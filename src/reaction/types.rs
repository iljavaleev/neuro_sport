use leptos::{prelude::*};
use crate::reaction::utils::{to_minuts_and_seconds, invoke};
use serde::{Deserialize, Serialize, Serializer};
use leptos::task::spawn_local;
use crate::reaction::sound::types::SoundSignalItem;

use icondata::Icon; 

#[derive(Debug, Clone, Copy)]
pub struct TimerStruct{
    pub time_left: RwSignal<i64>,
    pub minutes: RwSignal<String>,
    pub seconds: RwSignal<String>, 
}

impl TimerStruct{
    pub fn new(time_to_count: i64) -> Self {
        let (minutes_display, seconds_display) = 
            to_minuts_and_seconds(time_to_count);
        
        Self{
                time_left: RwSignal::new(time_to_count),
                minutes: RwSignal::new(minutes_display),
                seconds: RwSignal::new(seconds_display),
        }
    }

    pub fn update_display(&self){
        let (minuts_display, seconds_display) = 
            to_minuts_and_seconds(self.time_left.get_untracked());
        
        
        *self.minutes.write() = minuts_display;
        *self.seconds.write() = seconds_display;
    }
 
}

#[derive(Clone)]
pub struct SoundButton {
    pub icon: &'static Icon,
    pub style: &'static str,
    pub path: String,
}

impl PartialEq for SoundButton {
    fn eq(&self, other: &SoundButton) -> bool { 
        self.icon == other.icon && self.path == other.path 
    }
}

impl Eq for SoundButton {}

fn serialize_sound_paths<S>(items: &[SoundSignalItem], serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let paths: Vec<&str> = items.iter().map(|i| i.sound_path.as_str()).collect();
    paths.serialize(serializer)
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)] 
pub struct UserOptions {
    #[serde(serialize_with = "serialize_sound_paths")]
    pub sounds: Vec<SoundSignalItem>,
    pub round_count: i64,
    pub prepare_time: i64,
    pub round_time: i64,
    pub on_touch: bool,
    pub rest_time: i64,
    pub signal_variants: Option<i32>,
    pub signal_freq: f64,
}


impl UserOptions {
    pub fn new()-> Self {
        Self {
            sounds: Vec::<SoundSignalItem>::new(),
            prepare_time: 5,
            round_count: 1, // если один раунд, то отдых не нужен
            round_time: 60,
            on_touch: false,
            rest_time: 10,
            signal_variants: Some(0),
            signal_freq: 3.0,
        }
    }
}

#[derive(Clone)]
pub struct TimerContext {
    pub user_options: UserOptions,
    pub view_timer: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UserExercise {
    pub id: i64,
    pub name: String,
}

#[derive(Clone, Copy)]
pub struct UserExerciseContext {
    pub exercises: RwSignal<Vec<UserExercise>>,
    pub selected_exercise: RwSignal<Option<UserExercise>>,
    pub is_loading: RwSignal<bool>,
}

impl UserExerciseContext {
    pub fn new() -> Self {
        Self {
            exercises: RwSignal::new(Vec::new()),
            selected_exercise: RwSignal::new(None),
            is_loading: RwSignal::new(false),
        }
    }

    pub fn load_for_user(&self, user_id: String) {
        let exercises_sig = self.exercises;
        let selected_sig = self.selected_exercise;
        let loading_sig = self.is_loading;

        loading_sig.set(true);
        spawn_local(async move {
            #[derive(Serialize)]
            struct Args {
                #[serde(rename = "userId")]
                user_id: String,
            }

            if let Ok(args) = serde_wasm_bindgen::to_value(&Args { user_id }) {
                if let Ok(res) = invoke("get_user_exercises", args).await {
                    if let Ok(list) = serde_wasm_bindgen::from_value::<Vec<UserExercise>>(res) {
                        if selected_sig.get_untracked().is_none() {
                            selected_sig.set(list.first().cloned());
                        }
                        exercises_sig.set(list);
                    }
                }
            }
            loading_sig.set(false);
        });
    }

    pub fn clear(&self) {
        self.exercises.set(Vec::new());
        self.selected_exercise.set(None);
    }
}

#[derive(Clone, Copy)]
pub struct RoundCallbacks {
    pub on_start: Callback<()>,
    pub on_pause: Callback<()>,
    pub on_resume: Callback<()>,
    pub on_abort: Callback<()>,
}