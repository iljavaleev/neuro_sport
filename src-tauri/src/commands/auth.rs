use argon2::{
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
    Argon2
};
use log::{info, error};
use tauri::State;
use crate::state::AppState;
use crate::types::{FrontendUser, UserResponse, OtpResponse, SessionData};
use lettre::{
    AsyncSmtpTransport, 
    AsyncTransport, 
    Message, 
    Tokio1Executor, 
    transport::smtp::authentication::Credentials
};
use rand::RngExt;
use chrono::{Utc, Duration};
use base64::{prelude::BASE64_STANDARD, Engine};
use sqlx::{QueryBuilder, Sqlite};
use uuid::Uuid;


#[tauri::command]
pub async fn create_user(
    state: State<'_, AppState>,
    user: FrontendUser,
) -> Result<(), String> {
    let new_id = uuid::Uuid::new_v4().to_string();
    let argon2 = Argon2::default();

    let password_hash = argon2
        .hash_password(user.password.as_bytes())
        .map_err(|e| e.to_string())?
        .to_string();

    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "INSERT INTO user (id, email, password_hash, date_of_birth, sex) VALUES ("
    );
    qb.push_bind(new_id);
    qb.push(", ");
    qb.push_bind(user.email);
    qb.push(", ");
    qb.push_bind(password_hash);
    qb.push(", ");
    qb.push_bind(user.date_of_birth);
    qb.push(", ");
    qb.push_bind(user.sex);
    qb.push(")");

    qb.build()
        .execute(&state.db)
        .await
        .map_err(|e| format!("Ошибка сохранения пользователя в БД: {}", e))?;

    Ok(())
}


#[tauri::command]
pub async fn check_user_exists(
    state: State<'_, AppState>,
    email: String,
) -> Result<UserResponse, String> {
    let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT id, email FROM user WHERE email = "
    );
    qb.push_bind(email);

    qb.build_query_as::<UserResponse>()
        .fetch_optional(&state.db)
        .await
        .map_err(|e| format!("Database error: {e}"))?
        .ok_or_else(|| "Пользователь не существует".to_string())
}



#[tauri::command]
async fn send_otp_code(recipient_email: String, body_text: String) -> Result<String, String> {
    let sender_email = "your_login@yandex.ru";
    let app_password = "your_yandex_app_password";

    let email = Message::builder()
        .from(
            format!("Sport Timer App <{sender_email}>")
                .parse()
                .map_err(|e| format!("Invalid sender: {e}"))?,
        )
        .to(recipient_email
            .parse()
            .map_err(|e| format!("Invalid recipient: {e}"))?)
        .subject("Код для смены пароля")
        .body(body_text)
        .map_err(|e| e.to_string())?;

    let creds = Credentials::new(sender_email.to_string(), app_password.to_string());

    let mailer = AsyncSmtpTransport::<Tokio1Executor>::relay("smtp.yandex.ru")
        .map_err(|e| format!("SMTP Relay Error: {e}"))?
        .credentials(creds)
        .build();

    match mailer.send(email).await {
        Ok(_) => Ok("Отправлено".to_string()),
        Err(err) => Err(format!("Ошибка при отправке письма: {err}")),
    }
}

#[tauri::command]
pub async fn request_password_reset_otp(
    email: String,
    state: State<'_, AppState>,
) -> Result<OtpResponse, String> {
    let pool = &state.db;
    let now = Utc::now();

    let mut select_qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT last_requested_at FROM otp_code WHERE email = "
    );
    select_qb.push_bind(&email);

    let last_req: Option<chrono::DateTime<Utc>> = select_qb
        .build_query_scalar()
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?;

    if let Some(last_time) = last_req {
        if now - last_time < Duration::seconds(30) {
            return Ok(OtpResponse {
                success: false,
                message: "Подождите 30 секунд перед повторным запросом".to_string(),
                code: None,
                auth_info: None,
            });
        }
    }

    // let code: u32 = rand::rng().random_range(100_000..999_999);
    // !!!
    let code: u32 = 111111;
    let code_str = code.to_string();
    let expires_at = now + Duration::minutes(5);

    let mut upsert_qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "INSERT INTO otp_code (email, code, expires_at, attempts, last_requested_at) VALUES ("
    );
    upsert_qb.push_bind(&email);
    upsert_qb.push(", ");
    upsert_qb.push_bind(&code_str);
    upsert_qb.push(", ");
    upsert_qb.push_bind(expires_at);
    upsert_qb.push(", 0, ");
    upsert_qb.push_bind(now);
    upsert_qb.push(
        ") ON CONFLICT(email) DO UPDATE SET \
         code = excluded.code, \
         expires_at = excluded.expires_at, \
         attempts = 0, \
         last_requested_at = excluded.last_requested_at"
    );

    upsert_qb
        .build()
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(OtpResponse {
        success: true,
        message: "Код подтверждения отправлен на вашу почту".to_string(),
        ..Default::default()
    })

    // !!!!
    // match send_otp_code(email.clone(), code_str).await {
    //     Ok(_) => {
    //         Ok(OtpResponse {
    //             success: true,
    //             message: "Код подтверждения отправлен на вашу почту".to_string(),
    //            ..Default::default()
    //         })
    //     },
    //     Err(err) => {
    //         error!("{}", err);
    //         Ok(OtpResponse {
    //             success: false,
    //             message: "Не удалось отправить код на почту".to_string(),
    //             ..Default::default()
    //         })
    //     }
            
    // }
}

#[derive(sqlx::FromRow)]
struct OtpRow {
    code: String,
    expires_at: chrono::NaiveDateTime,
    attempts: i64,
}

#[tauri::command]
pub async fn verify_password_reset_otp(
    email: String,
    code: String,
    state: State<'_, AppState>,
) -> Result<OtpResponse, String> {
    let pool = &state.db;
    let now = Utc::now().naive_utc();

    let mut select_qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT code, expires_at, attempts FROM otp_code WHERE email = "
    );
    select_qb.push_bind(&email);

    let otp = match select_qb
        .build_query_as::<OtpRow>()
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?
    {
        Some(r) => r,
        None => {
            return Ok(OtpResponse {
                success: false,
                message: "Код не запрашивался".to_string(),
                ..Default::default()
            });
        }
    };

    let fail_string = if otp.attempts >= 3 {
        Some("Превышено число попыток. Запросите код заново".to_string())
    } else if now > otp.expires_at {
        Some("Срок действия кода истек".to_string())
    } else {
        None
    };

    if let Some(msg) = fail_string {
        let mut del_qb: QueryBuilder<Sqlite> = QueryBuilder::new(
            "DELETE FROM otp_code WHERE email = "
        );
        del_qb.push_bind(&email);
        del_qb.build().execute(pool).await.ok();

        return Ok(OtpResponse {
            success: false,
            message: msg,
            ..Default::default()
        });
    }

    if otp.code == code {
        let mut del_qb: QueryBuilder<Sqlite> = QueryBuilder::new(
            "DELETE FROM otp_code WHERE email = "
        );
        del_qb.push_bind(&email);
        del_qb.build().execute(pool).await.ok();

        let reset_expires_at = Utc::now() + chrono::Duration::minutes(10);
        let raw_token = format!("{}|{}", email, reset_expires_at.to_rfc3339());
        let reset_token = BASE64_STANDARD.encode(raw_token);

        Ok(OtpResponse {
            success: true,
            message: "Код подтвержден".to_string(),
            code: Some(reset_token),
            auth_info: None,
        })
    } else {
        let mut upd_qb: QueryBuilder<Sqlite> = QueryBuilder::new(
            "UPDATE otp_code SET attempts = attempts + 1 WHERE email = "
        );
        upd_qb.push_bind(&email);
        upd_qb.build().execute(pool).await.ok();

        Ok(OtpResponse {
            success: false,
            message: "Неверный код подтверждения".to_string(),
            ..Default::default()
        })
    }
}


#[tauri::command]
pub async fn update_user_password(
    code: String,
    new_password: String, 
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
   
    let decoded_bytes = BASE64_STANDARD.decode(code)
        .map_err(|_| "Невалидный токен сброса".to_string())?;
    let decoded_str = String::from_utf8(decoded_bytes)
        .map_err(|_| "Ошибка чтения данных токена".to_string())?;

    let parts: Vec<&str> = decoded_str.split('|').collect();
    if parts.len() != 2 {
        return Err("Неверный формат токена".to_string());
    }

    let email = parts[0];
    let expires_at_str = parts[1];

    let expires_at = chrono::DateTime::parse_from_rfc3339(expires_at_str)
        .map_err(|_| "Ошибка парсинга времени токена".to_string())?
        .with_timezone(&Utc);

    if Utc::now() > expires_at {
        return Err("Время действия ссылки на сброс пароля истекло".to_string());
    }


    let pool = &state.db;
    let argon2 = Argon2::default();
    
    let password_hash = argon2
        .hash_password(new_password.as_bytes())
        .map_err(|e| e.to_string())? 
        .to_string();
    

   let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
    "UPDATE user SET password_hash = "
    );
    qb.push_bind(&password_hash);
    qb.push(" WHERE email = ");
    qb.push_bind(&email);

    qb.build()
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok("Пароль успешно изменен".to_string())
}

#[tauri::command]
pub async fn check_user_password(
    id: String,
    passwd: String,
    state: State<'_, AppState>,
) -> Result<OtpResponse, String> {
    let mut select_qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT password_hash FROM user WHERE id = "
    );
    select_qb.push_bind(&id);

    let row: Option<String> = select_qb
        .build_query_scalar()
        .fetch_optional(&state.db)
        .await
        .map_err(|e| format!("Database error: {e}"))?;

    let db_hash = match row {
        Some(hash) => hash,
        None => {
            return Ok(OtpResponse {
                success: false,
                message: "Пользователь не найден".to_string(),
                ..Default::default()
            });
        }
    };

    let parsed_hash = PasswordHash::new(&db_hash)
        .map_err(|e| format!("Invalid password hash format in DB: {e}"))?;

    match Argon2::default().verify_password(passwd.as_bytes(), &parsed_hash) {
        Ok(_) => {
            let token = Uuid::new_v4().to_string();
            let expires_duration = Duration::days(14);
            let expires_at_ms = (Utc::now() + expires_duration).timestamp_millis() as f64;

            let mut insert_qb: QueryBuilder<Sqlite> = QueryBuilder::new(
                "INSERT INTO user_session (token, user_id, expires_at) VALUES ("
            );
            insert_qb.push_bind(&token);
            insert_qb.push(", ");
            insert_qb.push_bind(&id);
            insert_qb.push(", ");
            insert_qb.push_bind(expires_at_ms);
            insert_qb.push(")");

            insert_qb
                .build()
                .execute(&state.db)
                .await
                .map_err(|e| format!("Failed to save auth token: {e}"))?;

            Ok(OtpResponse {
                success: true,
                message: "Пароль верный".to_string(),
                code: None,
                auth_info: Some(SessionData {
                    user_id: id,
                    token,
                    expires_at: expires_at_ms,
                }),
            })
        }
        Err(_) => Ok(OtpResponse {
            success: false,
            message: "Неверный пароль".to_string(),
            ..Default::default()
        }),
    }
}

#[derive(sqlx::FromRow)]
struct SessionRow {
    user_id: String,
    expires_at: f64,
}

#[tauri::command]
pub async fn verify_user_token(
    token: String,
    state: State<'_, AppState>,
) -> Result<Option<SessionData>, String> {
    let now_ms = Utc::now().timestamp_millis() as f64;

    let mut select_qb: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT user_id, expires_at FROM user_session WHERE token = "
    );
    select_qb.push_bind(&token);
    select_qb.push(" AND expires_at > ");
    select_qb.push_bind(now_ms);

    let row = select_qb
        .build_query_as::<SessionRow>()
        .fetch_optional(&state.db)
        .await
        .map_err(|e| format!("Database error: {e}"))?;

    match row {
        Some(r) => Ok(Some(SessionData {
            user_id: r.user_id,
            token,
            expires_at: r.expires_at,
        })),
        None => {
            let mut del_qb: QueryBuilder<Sqlite> = QueryBuilder::new(
                "DELETE FROM user_session WHERE token = "
            );
            del_qb.push_bind(&token);
            let _ = del_qb.build().execute(&state.db).await;

            Ok(None)
        }
    }
}


