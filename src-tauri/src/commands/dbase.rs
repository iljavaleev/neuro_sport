use tauri::State;
use crate::state::AppState;
use crate::types::{ExerciseStat};
use sqlx::{QueryBuilder, Sqlite};


#[tauri::command]
pub async fn save_workout_results(
    state: State<'_, AppState>,
    session_id: i64,
    duration_seconds: f64,
    completed_rounds: i64,
    metrics: serde_json::Value,
) -> Result<String, String> {
    let json_wrapper = sqlx::types::Json(metrics);

    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "INSERT INTO exercise_stats (session_id, duration_seconds, completed_rounds, additional_metrics) VALUES ("
    );
    qb.push_bind(session_id);
    qb.push(", ");
    qb.push_bind(duration_seconds);
    qb.push(", ");
    qb.push_bind(completed_rounds);
    qb.push(", ");
    qb.push_bind(json_wrapper);
    qb.push(")");

    qb.build()
        .execute(&state.db)
        .await
        .map_err(|e| format!("Ошибка сохранения метрик в БД: {}", e))?;

    Ok("Результаты тренировки успешно сохранены!".to_string())
}

#[tauri::command]
pub async fn get_workout_history_by_user(
    state: State<'_, AppState>,
    user_id: i64,
) -> Result<Vec<ExerciseStat>, String> {
    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        r#"
        SELECT 
            es.id, 
            es.session_id, 
            es.duration_seconds, 
            es.completed_rounds, 
            es.additional_metrics
        FROM exercise_stats es
        JOIN session s ON es.session_id = s.id
        WHERE s.user_id = 
        "#
    );
    qb.push_bind(user_id);
    qb.push(" ORDER BY s.session_date DESC");

    let history = qb
        .build_query_as::<ExerciseStat>()
        .fetch_all(&state.db)
        .await
        .map_err(|e| format!("Не удалось загрузить историю: {}", e))?;

    Ok(history)
}
