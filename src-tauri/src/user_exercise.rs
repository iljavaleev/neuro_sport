use sqlx::{SqlitePool};
use tauri::State;
use crate::state::AppState;
use crate::types::UserExercise;

#[tauri::command]
pub async fn get_user_exercises(
    state: State<'_, AppState>,
    user_id: String,
) -> Result<Vec<UserExercise>, String> {
    sqlx::query_as!(
        UserExercise,
        r#"
        SELECT id as "id!: i64", name
        FROM user_exercise
        WHERE user_id = ?
        ORDER BY created_at ASC
        "#,
        user_id
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| format!("Ошибка загрузки пользовательских упражнений: {}", e))
}

#[tauri::command]
pub async fn add_user_exercise(
    state: State<'_, AppState>,
    user_id: String,
    name: String,
) -> Result<UserExercise, String> {
    let trimmed_name = name.trim().to_string();
    if trimmed_name.is_empty() {
        return Err("Название упражнения не может быть пустым".into());
    }

    let res = sqlx::query!(
        r#"
        INSERT INTO user_exercise (user_id, name)
        SELECT ?, ?
        WHERE (SELECT COUNT(*) FROM user_exercise WHERE user_id = ?) < 100
        "#,
        user_id,
        trimmed_name,
        user_id
    )
    .execute(&state.db)
    .await
    .map_err(|e| format!("Ошибка добавления (возможно, такое название уже есть): {}", e))?;

    if res.rows_affected() == 0 {
        return Err("Достигнут максимальный лимит упражнений (150)".into());
    }

    Ok(UserExercise {
        id: res.last_insert_rowid(),
        name: trimmed_name,
    })
}

#[tauri::command]
pub async fn delete_user_exercise(
    state: State<'_, AppState>,
    user_id: String,
    id: i64,
) -> Result<(), String> {
    sqlx::query!(
        r#"
        DELETE FROM user_exercise
        WHERE id = ? AND user_id = ?
        "#,
        id,
        user_id
    )
    .execute(&state.db)
    .await
    .map_err(|e| format!("Ошибка удаления упражнения: {}", e))?;

    Ok(())
}