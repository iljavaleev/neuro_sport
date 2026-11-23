use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Serialize;
use crate::auth::AuthContext;
use crate::reaction::types::{UserExerciseContext, UserExercise};
use crate::reaction::utils::invoke;


#[component]
pub fn UserExerciseView(
    selected: RwSignal<Option<UserExercise>>,
    placeholder: String
) -> impl IntoView {
    let auth_ctx = use_context::<AuthContext>().expect("AuthContext не найден");
    let user_ex_ctx = use_context::<UserExerciseContext>().expect("UserExerciseContext не найден");

    let input_text = RwSignal::new(String::new());
    let error_msg = RwSignal::new(Option::<String>::None);

    let filtered_exercises = Memo::new(move |_| {
        let query = input_text.get().to_lowercase();
        user_ex_ctx
            .exercises
            .get()
            .into_iter()
            .filter(|ex| ex.name.to_lowercase().contains(&query))
            .collect::<Vec<_>>()
    });

    let can_add = Memo::new(move |_| {
        let trimmed = input_text.get().trim().to_lowercase();
        if trimmed.is_empty() {
            return false;
        }
        !user_ex_ctx
            .exercises
            .get()
            .iter()
            .any(|ex| ex.name.to_lowercase() == trimmed)
    });

    let on_add = move |_| {
        let Some(user_id) = auth_ctx.get_user_id() else {
            return;
        };
        let name = input_text.get_untracked().trim().to_lowercase().to_string();
        if name.is_empty() {
            return;
        }

        error_msg.set(None);
        spawn_local(async move {
            #[derive(Serialize)]
            struct AddArgs {
                #[serde(rename = "userId")]
                user_id: String,
                name: String,
            }

            if let Ok(args) = serde_wasm_bindgen::to_value(&AddArgs { user_id, name }) {
                match invoke("add_user_exercise", args).await {
                    Ok(res) => {
                        if let Ok(new_ex) = serde_wasm_bindgen::from_value::<UserExercise>(res) {
                            user_ex_ctx.exercises.update(|list| list.push(new_ex.clone()));
                            user_ex_ctx.selected_exercise.set(Some(new_ex));
                            input_text.set(String::new());
                        }
                    }
                    Err(err) => {
                        error_msg.set(err.as_string());
                    }
                }
            }
        });
    };

    let on_delete = move |id: i64| {
        let Some(user_id) = auth_ctx.get_user_id() else {
            return;
        };

        spawn_local(async move {
            #[derive(Serialize)]
            struct DelArgs {
                #[serde(rename = "userId")]
                user_id: String,
                id: i64,
            }

            if let Ok(args) = serde_wasm_bindgen::to_value(&DelArgs { user_id, id }) {
                if invoke("delete_user_exercise", args).await.is_ok() {
                    user_ex_ctx.exercises.update(|list| {
                        list.retain(|ex| ex.id != id);
                    });
                    if user_ex_ctx
                        .selected_exercise
                        .get_untracked()
                        .as_ref()
                        .map(|ex| ex.id == id)
                        .unwrap_or(false)
                    {
                        user_ex_ctx.selected_exercise.set(None);
                    }
                }
            }
        });
    };

        view! {
        <div class="exercise-manager">
            <div class="exercise-input-group">
                <input
                    type="text"
                    class="exercise-input"
                    placeholder=placeholder
                    disabled=move || user_ex_ctx.is_loading.get()
                    prop:value=move || input_text.get()
                    on:input=move |ev| input_text.set(event_target_value(&ev))
                    on:keydown=move |ev| {
                        if ev.key() == "Enter" && can_add.get_untracked() {
                            on_add(());
                        }
                    }
                />
                <Show when=move || can_add.get() && !user_ex_ctx.is_loading.get()>
                    <button type="button" class="btn-add" on:click=move |_| on_add(())>
                        "+ Добавить"
                    </button>
                </Show>
            </div>

            <Show when=move || error_msg.get().is_some()>
                <p class="error-message">{move || error_msg.get().unwrap_or_default()}</p>
            </Show>

            <Show
                when=move || !user_ex_ctx.is_loading.get()
                fallback=|| view! {
                    <div class="loading-container">
                        <span class="spinner"></span>
                        <span>"Загрузка упражнений..."</span>
                    </div>
                }
            >
                <Show
                    when=move || !filtered_exercises.get().is_empty()
                    fallback=move || {
                        let empty_msg = if user_ex_ctx.exercises.get().is_empty() {
                            "Список пуст. Введите название выше, чтобы добавить первое движение."
                        } else {
                            "Совпадений не найдено. Нажмите «+ Добавить», чтобы сохранить это движение."
                        };
                        view! {
                            <p class="empty-exercises-text">{empty_msg}</p>
                        }
                    }
                >
                    <ul class="user-exercise-list">
                        <For
                            each=move || filtered_exercises.get()
                            key=|ex| ex.id
                            children=move |ex| {
                                let ex_for_select = ex.clone();
                                let ex_id = ex.id;

                                let is_selected = move || {
                                    user_ex_ctx
                                        .selected_exercise
                                        .get()
                                        .map(|s| s.id == ex_id)
                                        .unwrap_or(false)
                                };

                                view! {
                                    <li
                                        class="user-exercise-item"
                                        class:selected=is_selected
                                        on:click=move |_| {
                                            user_ex_ctx.selected_exercise.set(Some(ex_for_select.clone()));
                                        }
                                    >
                                        <span class="exercise-name">{ex.name}</span>
                                        <button
                                            type="button"
                                            class="btn-delete"
                                            on:click=move |ev| {
                                                ev.stop_propagation();
                                                on_delete(ex_id);
                                            }
                                        >
                                            "✕"
                                        </button>
                                    </li>
                                }
                            }
                        />
                    </ul>
                </Show>
            </Show>
        </div>
    }

}
