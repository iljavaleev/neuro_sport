use serde::{Deserialize, Serialize, Serializer};
use crate::reaction::types::{UserExercise, BaseTimerContext};
use leptos::{prelude::*};
use icondata::Icon; 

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

fn serialize_sound_paths<S>(items: &[SoundSignalItem], serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let paths: Vec<&str> = items.iter().map(|i| i.sound_path.as_str()).collect();
    paths.serialize(serializer)
}


#[derive(Debug, Clone, Deserialize, Serialize, Default)] 
pub struct SoundTimerContext {
    #[serde(serialize_with = "serialize_sound_paths")]
    pub sounds: Vec<SoundSignalItem>,
}


impl SoundTimerContext {
    pub fn new()-> Self {
        Self {
            sounds: Vec::<SoundSignalItem>::new(),
        }
    }
}


#[derive(Clone, Deserialize, Serialize, Default)] 
pub struct UserOptions{
    #[serde(flatten)]
    pub sound_part: SoundTimerContext,
    #[serde(flatten)]
    pub base_part: BaseTimerContext,
}