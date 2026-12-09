use tauri::State;
use crate::state::AppState;
use crate::types::UserExercise;
use sqlx::{QueryBuilder, Sqlite};

#[tauri::command]
pub async fn get_user_exercises(
    state: State<'_, AppState>,
    user_id: String,
) -> Result<Vec<UserExercise>, String> {
    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT id, name, kind FROM user_exercise WHERE user_id = "
    );
    qb.push_bind(user_id);
    qb.push(" ORDER BY created_at ASC");

    qb.build_query_as::<UserExercise>()
        .fetch_all(&state.db)
        .await
        .map_err(|e| format!("Ошибка загрузки пользовательских упражнений: {}", e))
}


#[tauri::command]
pub async fn add_user_exercise(
    state: State<'_, AppState>,
    user_id: String,
    name: String,
    kind: i8,
) -> Result<UserExercise, String> {
    let trimmed_name = name.trim().to_string();
    if trimmed_name.is_empty() {
        return Err("Название упражнения не может быть пустым".into());
    }

    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "INSERT INTO user_exercise (user_id, name, kind) SELECT "
    );
    qb.push_bind(&user_id);
    qb.push(", ");
    qb.push_bind(&trimmed_name);
    qb.push(", ");
    qb.push_bind(kind);
    qb.push(" WHERE (SELECT COUNT(*) FROM user_exercise WHERE user_id = ");
    qb.push_bind(&user_id);
    qb.push(") < 150");

    let res = qb
        .build()
        .execute(&state.db)
        .await
        .map_err(|e| format!("Ошибка добавления (возможно, такое название уже есть): {}", e))?;

    if res.rows_affected() == 0 {
        return Err("Достигнут максимальный лимит упражнений (150)".into());
    }

    Ok(UserExercise {
        id: res.last_insert_rowid(),
        name: trimmed_name,
        kind,
    })
}


#[tauri::command]
pub async fn delete_user_exercise(
    state: State<'_, AppState>,
    user_id: String,
    id: i64,
) -> Result<(), String> {
    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "DELETE FROM user_exercise WHERE id = "
    );
    qb.push_bind(id);
    qb.push(" AND user_id = ");
    qb.push_bind(user_id);

    qb.build()
        .execute(&state.db)
        .await
        .map_err(|e| format!("Ошибка удаления упражнения: {}", e))?;

    Ok(())
}