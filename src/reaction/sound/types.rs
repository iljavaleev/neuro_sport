use serde::{Deserialize, Serialize};
use crate::reaction::types::UserExercise;


#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SoundSignalItem {
    pub sound_path: String,                 
    pub exercise: Option<UserExercise>, 
}