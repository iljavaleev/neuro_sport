use leptos::prelude::*;
use leptos::task::spawn_local;
use crate::auth::AuthContext;
use crate::reaction::utils::invoke;
use crate::reaction::types::{BaseTimerContext, RoundCallbacks, TimerStruct, UserExercise, UserExerciseContext};
use serde::{Deserialize, Serialize};
use serde_wasm_bindgen::to_value;
use std::time;
use leptos::logging::error;
use crate::reaction::types::ExerciseKind;

use nucleo_matcher::{
    pattern::{AtomKind, CaseMatching, Normalization, Pattern},
    Config, Matcher, Utf32Str,
};

#[derive(Clone, PartialEq)]
enum ConfirmAction {
    Add(String),
    Delete(UserExercise),
}


#[component]
pub fn UserExerciseView(
    selected: RwSignal<Option<UserExercise>>, 
    #[prop(default = ExerciseKind::Stimulus)] kind: ExerciseKind,
) -> impl IntoView {
    let auth_ctx = use_context::<AuthContext>().expect("AuthContext not found");
    let user_ex_ctx = use_context::<UserExerciseContext>().expect("UserExerciseContext not found");

    let input_text = RwSignal::new(
        selected
            .get_untracked()
            .map(|ex| ex.name)
            .unwrap_or_default(),
    );
    let is_open = RwSignal::new(false);
    let confirm_action = RwSignal::new(Option::<ConfirmAction>::None);
    let error_msg = RwSignal::new(Option::<String>::None);

    Effect::new(move |_| {
        if let Some(ex) = selected.get() {
            input_text.set(ex.name);
        }
    });

    let filtered_exercises = Memo::new(move |_| {
        let query = input_text.get().trim().to_string();
        
        let by_kind: Vec<UserExercise> = user_ex_ctx
            .exercises
            .get()
            .into_iter()
            .filter(|ex| ex.kind == kind.as_i8())
            .collect();

        let is_exact_selected = selected
            .get()
            .map(|s| s.name.to_lowercase() == query.to_lowercase())
            .unwrap_or(false);

        if query.is_empty() || is_exact_selected {
            return by_kind;
        }

        let mut matcher = Matcher::new(Config::DEFAULT);
        let pattern = Pattern::new(
            &query,
            CaseMatching::Ignore,
            Normalization::Smart,
            AtomKind::Fuzzy,
        );

        let mut buf = Vec::new();
        let mut scored: Vec<(u32, UserExercise)> = by_kind
            .into_iter()
            .filter_map(|ex| {
                let haystack = Utf32Str::new(&ex.name, &mut buf);
                pattern.score(haystack, &mut matcher).map(|score| (score, ex))
            })
            .collect();

        scored.sort_by(|a, b| b.0.cmp(&a.0));
        scored.into_iter().map(|(_, ex)| ex).collect()
    });

    let exact_match = Memo::new(move |_| {
        let trimmed = input_text.get().trim().to_lowercase();
        if trimmed.is_empty() {
            return None;
        }
        user_ex_ctx
            .exercises
            .get()
            .into_iter()
            .find(|ex| ex.kind == kind.as_i8() && ex.name.to_lowercase() == trimmed)
    });

    let can_add = Memo::new(move |_| {
        let trimmed = input_text.get().trim().to_lowercase();

        let below_100 = user_ex_ctx.exercises.with(|exs| exs.len() < 150);

        !trimmed.is_empty() && below_100 && exact_match.get().is_none()
    });

    let execute_add = move |name: String| {
        let Some(user_id) = auth_ctx.get_user_id() else {
            return;
        };

        error_msg.set(None);
        confirm_action.set(None);

        spawn_local(async move {
            #[derive(Serialize)]
            struct AddArgs {
                #[serde(rename = "userId")]
                user_id: String,
                name: String,
                kind: i8,
            }

            if let Ok(args) = serde_wasm_bindgen::to_value(&AddArgs {
                user_id,
                name: name.clone(),
                kind: kind.clone().as_i8(),
            }) {
                match invoke("add_user_exercise", args).await {
                    Ok(res) => {
                        if let Ok(new_ex) = serde_wasm_bindgen::from_value::<UserExercise>(res) {
                            user_ex_ctx.exercises.update(|list| list.push(new_ex.clone()));
                            selected.set(Some(new_ex.clone()));
                            input_text.set(new_ex.name);
                            is_open.set(false);
                        }
                    }
                    Err(err) => {
                        error_msg.set(err.as_string());
                    }
                }
            }
        });
    };

    
    let execute_delete = move |ex_to_del: UserExercise| {
        let Some(user_id) = auth_ctx.get_user_id() else {
            return;
        };

        error_msg.set(None);
        confirm_action.set(None);

        spawn_local(async move {
            #[derive(Serialize)]
            struct DelArgs {
                #[serde(rename = "userId")]
                user_id: String,
                id: i64,
            }

            let del_id = ex_to_del.id;
            if let Ok(args) = serde_wasm_bindgen::to_value(&DelArgs {
                user_id,
                id: del_id,
            }) {
                if invoke("delete_user_exercise", args).await.is_ok() {
                    user_ex_ctx.exercises.update(|list| {
                        list.retain(|ex| ex.id != del_id);
                    });

                    if selected
                        .get_untracked()
                        .as_ref()
                        .map(|s| s.id == del_id)
                        .unwrap_or(false)
                    {
                        selected.set(None);
                    }
                    input_text.set(String::new());
                    is_open.set(false);
                }
            }
        });
    };

    view! {
        <div class="exercise-combobox">
            <div class="combobox-input-wrapper">
                <input
                    type="text"
                    class="exercise-input combobox-input"
                    placeholder="Выбор действия"
                    disabled=move || user_ex_ctx.is_loading.get()
                    prop:value=move || input_text.get()
                    on:focus=move |_| {
                        if confirm_action.get_untracked().is_none() {
                            is_open.set(true);
                        }
                    }
                    on:blur=move |_| {
                        is_open.set(false);
                    }
                    on:input=move |ev| {
                        let val = event_target_value(&ev);
                        input_text.set(val.clone());
                        confirm_action.set(None);
                        is_open.set(true);

                        if let Some(cur) = selected.get_untracked() {
                            if cur.name.to_lowercase() != val.trim().to_lowercase() {
                                selected.set(None);
                            }
                        }
                    }
                    on:keydown=move |ev| {
                        if ev.key() == "Enter" {
                            ev.prevent_default();
                            if can_add.get_untracked() {
                                let name = input_text.get_untracked().trim().to_lowercase();
                                confirm_action.set(Some(ConfirmAction::Add(name)));
                                is_open.set(false);
                            } else if let Some(first) = filtered_exercises.get_untracked().first() {
                                selected.set(Some(first.clone()));
                                input_text.set(first.name.clone());
                                is_open.set(false);
                            }
                        } else if ev.key() == "Escape" {
                            is_open.set(false);
                            confirm_action.set(None);
                        }
                    }
                />

                <div class="combobox-actions">
                    <Show when=move || can_add.get() && !user_ex_ctx.is_loading.get()>
                        <button
                            type="button"
                            class="combobox-action-btn add"
                            title="Добавить новое движение"
                            on:mousedown=move |ev| {
                                ev.prevent_default();
                                let name = input_text.get_untracked().trim().to_lowercase();
                                if !name.is_empty() {
                                    is_open.set(false);
                                    confirm_action.set(Some(ConfirmAction::Add(name)));
                                }
                            }
                        >
                            "+"
                        </button>
                    </Show>

                    <Show when=move || exact_match.get().is_some() && !user_ex_ctx.is_loading.get()>
                        <button
                            type="button"
                            class="combobox-action-btn remove"
                            title="Удалить движение из списка"
                            on:mousedown=move |ev| {
                                ev.prevent_default();
                                if let Some(ex) = exact_match.get_untracked() {
                                    is_open.set(false);
                                    confirm_action.set(Some(ConfirmAction::Delete(ex)));
                                }
                            }
                        >
                            "−"
                        </button>
                    </Show>
                </div>
            </div>

            <Show when=move || confirm_action.get().is_some()>
                {move || match confirm_action.get() {
                    Some(ConfirmAction::Add(name)) => {
                        let name_for_btn = name.clone();
                        view! {
                            <div class="combobox-confirm-bar">
                                <span class="confirm-text">
                                    "Добавить " <strong>{format!("«{}»", name)}</strong> " в список?"
                                </span>
                                <div class="confirm-btns">
                                    <button
                                        type="button"
                                        class="confirm-btn-yes"
                                        on:click=move |_| execute_add(name_for_btn.clone())
                                    >
                                        "Добавить"
                                    </button>
                                    <button
                                        type="button"
                                        class="confirm-btn-no"
                                        on:click=move |_| confirm_action.set(None)
                                    >
                                        "Отмена"
                                    </button>
                                </div>
                            </div>
                        }.into_any()
                    }
                    Some(ConfirmAction::Delete(ex)) => {
                        let ex_name = ex.name.clone();
                        let ex_for_btn = ex.clone();
                        view! {
                            <div class="combobox-confirm-bar danger">
                                <span class="confirm-text">
                                    "Удалить " <strong>{format!("«{}»", ex_name)}</strong> " навсегда?"
                                </span>
                                <div class="confirm-btns">
                                    <button
                                        type="button"
                                        class="confirm-btn-danger"
                                        on:click=move |_| execute_delete(ex_for_btn.clone())
                                    >
                                        "Удалить"
                                    </button>
                                    <button
                                        type="button"
                                        class="confirm-btn-no"
                                        on:click=move |_| confirm_action.set(None)
                                    >
                                        "Отмена"
                                    </button>
                                </div>
                            </div>
                        }.into_any()
                    }
                    None => view! { <div></div> }.into_any(),
                }}
            </Show>

            <Show when=move || error_msg.get().is_some()>
                <p class="error-message">{move || error_msg.get().unwrap_or_default()}</p>
            </Show>

            <Show when=move || is_open.get() && confirm_action.get().is_none()>
                <div class="combobox-dropdown">
                    <Show
                        when=move || !user_ex_ctx.is_loading.get()
                        fallback=|| view! {
                            <div class="loading-container">
                                <span class="spinner"></span>
                                <span>"Загрузка..."</span>
                            </div>
                        }
                    >
                        <Show
                            when=move || !filtered_exercises.get().is_empty()
                            fallback=move || {
                                let hint = if user_ex_ctx.exercises.get().is_empty() {
                                    "Список пуст. Введите название и нажмите «+»."
                                } else {
                                    "Совпадений нет. Нажмите «+», чтобы создать."
                                };
                                view! {
                                    <div class="combobox-empty">{hint}</div>
                                }
                            }
                        >
                            <ul class="combobox-list">
                                <For
                                    each=move || filtered_exercises.get()
                                    key=|ex| ex.id
                                    children=move |ex| {
                                        let ex_for_click = ex.clone();
                                        let ex_id = ex.id;
                                        let is_chosen = move || {
                                            selected
                                                .get()
                                                .map(|s| s.id == ex_id)
                                                .unwrap_or(false)
                                        };

                                        view! {
                                            <li
                                                class="combobox-option"
                                                class:chosen=is_chosen
                                                on:mousedown=move |ev| {
                                                    ev.prevent_default();
                                                    selected.set(Some(ex_for_click.clone()));
                                                    input_text.set(ex_for_click.name.clone());
                                                    is_open.set(false);
                                                }
                                            >
                                                <span>{ex.name}</span>
                                                <Show when=is_chosen>
                                                    <span class="combobox-check">"✓"</span>
                                                </Show>
                                            </li>
                                        }
                                    }
                                />
                            </ul>
                        </Show>
                    </Show>
                </div>
            </Show>
        </div>
    }
}

#[component]
pub fn Timer(time_to_count: i64, ended: Option<RwSignal<bool>>) -> impl IntoView {
    let timer_struct = TimerStruct::new(time_to_count);

    let play_sound = move || {
        spawn_local(async move {
            #[derive(Serialize, Deserialize)]
            struct SoundArgs {
                #[serde(rename = "filePath")]
                file_path: String,
            }

            let args = to_value(&SoundArgs {
                file_path: "prepare/prepare_timer.mp3".to_string(),
            })
            .unwrap();

            if let Err(js_error) = invoke("play_sound", args).await {
                let error_msg: String = serde_wasm_bindgen::from_value(js_error)
                    .unwrap_or_else(|_| "Unknown Tauri backend error".to_string());
                error!("{}", error_msg);
            }
        });
    };

    let try_handle: RwSignal<Option<IntervalHandle>> = RwSignal::new(None);

    let interval_cb = move || {
        if *timer_struct.time_left.read() == 4 {
            play_sound();
        }

        if *timer_struct.time_left.read() > 0 {
            *timer_struct.time_left.write() = timer_struct.time_left.get() - 1;
            timer_struct.update_display();
        }

        if *timer_struct.time_left.read() == 0 {
            if let Some(handle) = try_handle
                .try_update(|h| h.take())
                .flatten() {
                handle.clear();
            }
            if let Some(end) = ended {
                end.set(true);
            }
        }
    };

    try_handle.set(set_interval_with_handle(interval_cb, time::Duration::from_secs(1)).ok());

    if try_handle.get_untracked().is_none() {
        return view! { <div>"Something went wrong"</div> }.into_any();
    }

    on_cleanup(move || {
        if let Some(handle) = try_handle.try_update(|h| h.take()).flatten() {
            handle.clear();
        }
    });

    view! {
        <div class="timer-view-card">
            <div class="timer-countdown">
                {move || format!("{:02}:{:02}", timer_struct.minutes.get(), timer_struct.seconds.get())}
            </div>
        </div>
    }
    .into_any()
}

#[component]
pub fn BaseRoundTimer(
    time_to_count: i64,
    ended: Option<RwSignal<bool>>,
    callbacks: RoundCallbacks,
    children: ChildrenFn,
) -> impl IntoView {
    let timer_context =
        use_context::<RwSignal<BaseTimerContext>>().expect("To find the count signal in context");

    let timer_struct = TimerStruct::new(time_to_count);

    let is_finished = RwSignal::new(false);
    let buttons_visible = RwSignal::new(false);

    let play_end_sound = move || {
        spawn_local(async move {
            #[derive(Serialize, Deserialize)]
            struct SoundArgs {
                #[serde(rename = "filePath")]
                file_path: String,
            }
            let args = to_value(&SoundArgs {
                file_path: "prepare/end_of_round.mp3".to_string(),
            })
            .unwrap();

            if let Err(js_error) = invoke("play_sound", args).await {
                let error_msg: String = serde_wasm_bindgen::from_value(js_error)
                    .unwrap_or_else(|_| "Unknown Tauri backend error".to_string());
                error!("{}", error_msg);
            }
        });
    };

    let try_handle: RwSignal<Option<IntervalHandle>> = RwSignal::new(None);

    let interval_cb = move || {
        if *timer_struct.time_left.read() == 1 {
            callbacks.on_abort.run(());
            play_end_sound();
        }
        if *timer_struct.time_left.read() > 0 {
            *timer_struct.time_left.write() = timer_struct.time_left.get() - 1;
            timer_struct.update_display();
        }

        if *timer_struct.time_left.read() == 0 {
            if let Some(handle) = try_handle.try_update(|h| h.take()).flatten() {
                handle.clear();
            }

            if timer_context.get_untracked().round_count > 1 {
                timer_context.update(|opt| {
                    opt.prepare_time = opt.rest_time;
                    opt.round_count -= 1;
                });
                if let Some(end) = ended {
                    end.set(false);
                }
            } else {
                is_finished.set(true);
            }
        }
    };

    try_handle.set(set_interval_with_handle(interval_cb, time::Duration::from_secs(1)).ok());
    callbacks.on_start.run(());

    on_cleanup(move || {
        if let Some(handle) = try_handle.try_update(|h| h.take()).flatten() {
            handle.clear();
        }
    });

    let reset_timer = move || {
        *timer_struct.time_left.write() = time_to_count;
        timer_struct.update_display();
    };

    let resume_timer = move || {
        if let Some(handle) = try_handle.try_update(|h| h.take()).flatten() {
            handle.clear();
        }
        try_handle.set(set_interval_with_handle(interval_cb, time::Duration::from_secs(1)).ok());
    };


    let pause = move || {
        if let Some(handle) = try_handle.try_update(|h| h.take()).flatten() {
            handle.clear();
        }
        callbacks.on_pause.run(());
        buttons_visible.set(true);
    };

    view! {
       <div class="timer-page-layout">
        <div
            class="timer-view-card"
            class:finished=move || is_finished.get()
        >
            <span class="timer-status">
                {move || {
                    if is_finished.get() {
                        "Тренировка завершена!"
                    } else if buttons_visible.get() {
                        "Пауза"
                    } else {
                        "Раунд"
                    }
                }}
            </span>

            <div class="timer-countdown">
                {move || format!("{:02}:{:02}", timer_struct.minutes.get(), timer_struct.seconds.get())}
            </div>

            <Show // on-end start
                when=move || is_finished.get()
                fallback=move || view! {
                    // on pause start
                    <Show
                        when=move || buttons_visible.get()
                        fallback=move || view! {
                            <div class="timer-controls-row" style="grid-template-columns: 1fr;">
                                <button
                                    type="button"
                                    class="btn-primary"
                                    on:click=move |ev| {
                                        ev.prevent_default();
                                        pause();
                                    }
                                >
                                    "Пауза"
                                </button>
                            </div>
                        }
                    >
                        <div class="timer-controls-row">
                            <button
                                type="button"
                                class="btn-primary"
                                on:click=move |_| {
                                    resume_timer();
                                    callbacks.on_resume.run(());
                                    buttons_visible.set(false);
                                }
                            >
                                "Продолжить"
                            </button>
                            <button
                                type="button"
                                class="btn-secondary"
                                on:click=move |_| {
                                    callbacks.on_abort.run(());
                                    reset_timer();
                                    callbacks.on_start.run(());
                                    resume_timer();
                                    buttons_visible.set(false);
                                }
                            >
                                "Заново"
                            </button>
                        </div>
                        <button
                            type="button"
                            class="back-link"
                            on:click=move |_| {
                                timer_context.update(|opt| opt.view_timer = false);
                                if let Some(handle) = try_handle.try_update(|h| h.take()).flatten() {
                                    handle.clear();
                                }
                                callbacks.on_abort.run(());
                            }
                        >
                            "К настройкам"
                        </button>
                    </Show>
                } // on pause end
            >
                <div class="timer-controls-row">
                    <button
                        type="button"
                        class="btn-primary"
                        on:click=move |_| {
                            is_finished.set(false);
                            reset_timer();
                            callbacks.on_start.run(());
                            resume_timer();
                        }
                    >
                        "Заново"
                    </button>
                    <button
                        type="button"
                        class="btn-secondary"
                        on:click=move |_| {
                            timer_context.update(|opt| opt.view_timer = false);
                        }
                    >
                        "К настройкам"
                    </button>
                </div>
            </Show>// on-end end
        </div>

        <Show when=move || !is_finished.get()>
            <div class="action-wrapper">
                {children()}
            </div>
        </Show>
    </div>
}
}