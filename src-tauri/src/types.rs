use serde::{Serialize, Deserialize};

use chrono::{NaiveDate, NaiveDateTime};
use uuid::Uuid;
use sqlx::{FromRow};


#[derive(Debug, Clone, Serialize, Deserialize, FromRow, PartialEq)]
pub struct UserExercise {
    pub id: i64,
    pub name: String,
    pub kind: i8,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data")]
pub enum BackendSignal {
    ShowMovement { idx: usize },
    WaitTouch { idx: usize },
    ReactionUpdate { avg_ms: u64, count: usize },
}

#[derive(Debug, Clone, Deserialize)] 
pub struct UserOptions{
    pub sounds: Vec<String>,
     #[serde(default)]
    pub noise_sounds: Vec<String>,
    pub round_count: i64,
    pub prepare_time: i64,
    pub round_time: i64,
    pub on_touch: bool,
    pub rest_time: i64,
    pub signal_variants: Option<i32>,
    pub signal_freq: f64,
    pub volume: f32,
}


#[derive(Debug, Serialize, Deserialize,)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub date_of_birth: NaiveDate,
    pub sex: String,
    pub created_at: NaiveDateTime,
}


#[derive(Debug, Serialize, Deserialize)]
pub struct FrontendUser {
    pub email: String,
    pub password: String,
    pub date_of_birth: NaiveDate,
    pub sex: String,
}


#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UserResponse {
    pub id: String,
    pub email: String,
}


#[derive(Debug, Serialize, Deserialize,)]
pub struct Session {
    pub id: Uuid,
    pub user_id: i128,
    pub exercise_id: i128,
    pub date_of_birth: NaiveDateTime,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize,)]
pub struct Exercise {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AgilityMetrics {
    pub missed_signals: i64,
    pub avg_reaction_time_ms: f64,
    pub reaction_history: Vec<f64>, // Массив времени каждого касания
}


#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, Clone)]
pub struct ExerciseStat {
    pub id: i64,
    pub session_id: i64,
    pub duration_seconds: f64,
    pub completed_rounds: i64,
    pub additional_metrics: Option<sqlx::types::Json<serde_json::Value>>, 
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SessionData {
    pub user_id: String,
    pub token: String,
    pub expires_at: f64,
}

#[derive(Serialize, Deserialize, Default)]
pub struct OtpResponse {
    pub success: bool,
    pub message: String,
    pub code: Option<String>,
    pub auth_info: Option<SessionData>,
}