use core::time;
use leptos::prelude::*;
use leptos::logging::error;
use serde::{Deserialize, Serialize};
use serde_wasm_bindgen::to_value;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::spawn_local;

use crate::reaction::types::{TimerContext, TimerStruct, UserOptions};
use crate::reaction::utils::{invoke, invoke_no_args, tauri_listen};
use crate::utils::on_key_down;
use crate::reaction::sound::types::{BackendSignal, TauriEvent};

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
            if let Some(handle) = try_handle.try_update(|h| h.take()).flatten() {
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
                {move || format!("{:02} : {:02}", timer_struct.minutes.get(), timer_struct.seconds.get())}
            </div>
        </div>
    }
    .into_any()
}

#[derive(Clone, Copy)]
pub struct RoundCallbacks {
    pub on_start: Callback<()>,
    pub on_pause: Callback<()>,
    pub on_resume: Callback<()>,
    pub on_abort: Callback<()>,
}

#[component]
pub fn BaseRoundTimer(
    time_to_count: i64,
    ended: Option<RwSignal<bool>>,
    callbacks: RoundCallbacks,
    children: ChildrenFn,
) -> impl IntoView {
    let timer_context =
        use_context::<RwSignal<TimerContext>>().expect("To find the count signal in context");

    let timer_struct = TimerStruct::new(time_to_count);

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

            if timer_context.get_untracked().user_options.round_count > 1 {
                timer_context.update(|opt| {
                    opt.user_options.prepare_time = opt.user_options.rest_time;
                    opt.user_options.round_count -= 1;
                });
                if let Some(end) = ended {
                    end.set(false);
                }
            } else {
                timer_context.update(|opt| opt.view_timer = false);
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

    let buttons_visible = RwSignal::new(false);

    let pause = move || {
        if let Some(handle) = try_handle.try_update(|h| h.take()).flatten() {
            handle.clear();
        }
        callbacks.on_pause.run(());
        buttons_visible.set(true);
    };

    view! {
        <div class="timer-page-layout">
            <div class="timer-view-card">
                <span class="timer-status">
                    {move || {
                        if timer_struct.time_left.get() == 0 {
                            "Раунд завершен"
                        } else {
                            "Идет раунд"
                        }
                    }}
                </span>

                <div class="timer-countdown">
                    {move || format!("{:02}:{:02}", timer_struct.minutes.get(), timer_struct.seconds.get())}
                </div>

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
                        "Вернуться к настройкам"
                    </button>
                </Show>
            </div>

            <div class="action-wrapper">
                {children()}
            </div>
        </div>
    }
}

#[component]
pub fn SoundTimer() -> impl IntoView {
    let ended = RwSignal::new(false);
    let timer_context =
        use_context::<RwSignal<TimerContext>>().expect("To find the count signal in context");
    
    
    let sound_callbacks = RoundCallbacks {
        on_start: Callback::new(move |_| {
            spawn_local(async move {
                #[derive(Serialize)]
                struct RoundSoundArgs {
                    options: UserOptions,
                }

                let args = to_value(&RoundSoundArgs {
                    options: timer_context.get_untracked().user_options,
                })
                .unwrap();

                if let Err(js_error) = invoke("start_play_sound_round", args).await {
                    let error_msg: String = serde_wasm_bindgen::from_value(js_error)
                        .unwrap_or_else(|_| "Unknown Tauri backend error".to_string());
                    error!("{}", error_msg);
                }
            });
        }),

        on_pause: Callback::new(move |_| {
            spawn_local(async move {
                if let Err(js_error) = invoke_no_args("pause_play_sound_round").await {
                    let error_msg: String = serde_wasm_bindgen::from_value(js_error)
                        .unwrap_or_else(|_| "Unknown Tauri backend error".to_string());
                    error!("{}", error_msg);
                }
            });
        }),

        on_resume: Callback::new(move |_| {
            spawn_local(async move {
                if let Err(js_error) = invoke_no_args("resume_play_sound_round").await {
                    let error_msg: String = serde_wasm_bindgen::from_value(js_error)
                        .unwrap_or_else(|_| "Unknown Tauri backend error".to_string());
                    error!("{}", error_msg);
                }
            });
        }),

        on_abort: Callback::new(move |_| {
            spawn_local(async move {
                if let Err(js_error) = invoke_no_args("abort_play_sound_round").await {
                    let error_msg: String = serde_wasm_bindgen::from_value(js_error)
                        .unwrap_or_else(|_| "Unknown Tauri backend error".to_string());
                    error!("{}", error_msg);
                }
            });
        }),
    };

    view! {
        <Show
            when=move || ended.get()
            fallback=move || view! {
                <Timer
                    time_to_count=timer_context.get_untracked().user_options.prepare_time
                    ended=Some(ended)
                />
            }
        >
            <BaseRoundTimer
                time_to_count=timer_context.get_untracked().user_options.round_time
                ended=Some(ended)
                callbacks=sound_callbacks
            >
                <ClickView on_click=move || sound_callbacks.on_resume.run(()) />
            </BaseRoundTimer>
        </Show>
    }
}


#[component]
pub fn ClickView(
    #[prop(into)] on_click: Callback<()>,
    #[prop(default = "GO".to_string(), into)] label: String,
    #[prop(default = "circle-pulse-btn".to_string(), into)] class: String,
) -> impl IntoView {
    let draw_button = RwSignal::new(false);

    Effect::new(move |_| {
        spawn_local(async move {
            let callback = Closure::wrap(Box::new(move |event_obj: JsValue| {
                if let Ok(event) = serde_wasm_bindgen::from_value::<TauriEvent<BackendSignal>>(event_obj) {
                    if matches!(event.payload, BackendSignal::WaitTouch { .. }) {
                        draw_button.set(true);
                    }
                }
            }) as Box<dyn FnMut(JsValue)>);

            tauri_listen("backend-signal", callback.as_ref().unchecked_ref()).await;
            callback.forget();
        });
    });

    let handle_click = move || {
        if draw_button.get_untracked() {
            draw_button.set(false);
            on_click.run(());
        }
    };

    on_key_down(handle_click);

    view! {
        <Show when=move || draw_button.get()>
            <button
                type="button"
                class=class.clone()
                on:click=move |ev| {
                    ev.prevent_default();
                    handle_click();
                }
            >
                {label.clone()}
            </button>
        </Show>
    }
}


#[component]
pub fn MovementView() -> impl IntoView {
    let timer_context =
        use_context::<RwSignal<TimerContext>>().expect("TimerContext not found");

    let current_movement = RwSignal::new(Option::<String>::None);

    Effect::new(move |_| {
        spawn_local(async move {
            let callback = Closure::wrap(Box::new(move |event_obj: JsValue| {
                if let Ok(event) = serde_wasm_bindgen::from_value::<TauriEvent<BackendSignal>>(event_obj) {
                    let idx = match event.payload {
                        BackendSignal::ShowMovement { idx } | BackendSignal::WaitTouch { idx } => idx,
                    };

                    let movement_name = timer_context.with_untracked(|ctx| {
                        ctx.user_options
                            .sounds
                            .get(idx)
                            .and_then(|item| item.exercise.as_ref().map(|ex| ex.name.clone()))
                    });
                    current_movement.set(movement_name);
                }
            }) as Box<dyn FnMut(JsValue)>);

            tauri_listen("backend-signal", callback.as_ref().unchecked_ref()).await;
            callback.forget();
        });
    });

    view! {
        <Show when=move || current_movement.get().is_some()>
            <div class="active-movement-badge">
                {move || current_movement.get().unwrap_or_default()}
            </div>
        </Show>
    }
}
