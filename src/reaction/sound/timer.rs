use core::time;
use leptos::prelude::*;
use leptos::logging::error;
use serde::{Deserialize, Serialize};
use serde_wasm_bindgen::to_value;
use wasm_bindgen_futures::spawn_local;
use crate::reaction::types::{TimerContext, TimerStruct, UserOptions, RoundCallbacks};
use crate::reaction::utils::{invoke, invoke_no_args};
use crate::reaction::views::BaseRoundTimer;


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
                {move || format!("{:02}:{:02}", timer_struct.minutes.get(), timer_struct.seconds.get())}
            </div>
        </div>
    }
    .into_any()
}



#[component]
pub fn SoundTimer(children: ChildrenFn) -> impl IntoView {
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
           {
                let children = children.clone();
                view! {
                    <BaseRoundTimer
                        time_to_count=timer_context.get_untracked().user_options.round_time
                        ended=Some(ended)
                        callbacks=sound_callbacks
                    >
                        {children()}
                    </BaseRoundTimer>
                }
            }
        </Show>
    }
}

