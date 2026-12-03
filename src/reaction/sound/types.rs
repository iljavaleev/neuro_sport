use serde::{Deserialize, Serialize};
use crate::reaction::types::UserExercise;
use leptos::{prelude::*};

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