use serde::{Deserialize, Serialize, Serializer};
use crate::reaction::types::{UserExercise, BaseTimerContext};
use leptos::{prelude::*};
use icondata::Icon; 
use serde::ser::SerializeStruct;


#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SoundSignalItem {
    pub sound_path: String,                 
    pub exercise: Option<UserExercise>, 
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data")]
pub enum BackendSignal {
    ShowMovement { idx: usize },
    WaitTouch { idx: usize },
}

#[derive(Deserialize)]
pub struct TauriEvent<T> {
    pub payload: T,
}

#[slot]
pub struct BannerZone {
    pub children: ChildrenFn,
}

#[slot]
pub struct TimerZone {
    pub children: ChildrenFn,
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


#[derive(Debug, Clone, Default)] 
pub struct SoundTimerContext {
    pub sounds: Vec<SoundSignalItem>,
    pub noise_sounds: Vec<&'static str>,
    pub enable_noise: bool,   
    pub volume: f32,
    pub speed: f32,  
}


impl SoundTimerContext {
    pub fn new()-> Self {
        Self {
            sounds: Vec::new(),
            noise_sounds: Vec::new(),
            enable_noise: false,
            volume: 1.0,
            speed: 1.0,
        }
    }
}


#[derive(Clone, Serialize, Default)] 
pub struct UserOptions{
    #[serde(flatten)]
    pub sound_part: SoundTimerContext,
    #[serde(flatten)]
    pub base_part: BaseTimerContext,
}

impl Serialize for SoundTimerContext {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let target_paths: Vec<&str> = self
            .sounds
            .iter()
            .map(|item| item.sound_path.as_str())
            .collect();

        let noise_paths: &[&str] = if self.enable_noise {
            &self.noise_sounds
        } else {
            &[]
        };

        let mut state = serializer.serialize_struct("SoundTimerContext", 4)?;
        state.serialize_field("sounds", &target_paths)?;
        state.serialize_field("noise_sounds", noise_paths)?;
        state.serialize_field("volume", &self.volume)?;
        state.serialize_field("speed", &self.speed)?;
        state.end()
    }
}