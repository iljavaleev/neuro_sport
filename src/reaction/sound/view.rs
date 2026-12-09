use leptos::{prelude::*};
use crate::reaction::types::{UserExercise, RoundCallbacks, BaseTimerContext};
use leptos_icons::{Icon};
use std::sync::LazyLock;
use std::collections::HashMap;
use crate::utils::on_key_down;
use crate::reaction::views::UserExerciseView;
use leptos::logging::error;
use crate::view::{CollapsiblePanel, SignalCollapsibleCard};
use crate::reaction::sound::types::{ExsTypeContext, SoundTimerContext, BackendSignal, TauriEvent, BannerZone, TimerZone, SoundSignalItem, SoundButton, UserOptions};
use crate::reaction::utils::{tauri_listen, invoke, invoke_no_args};
use wasm_bindgen::{prelude::*, JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;
use std::collections::HashSet;
use crate::auth::AuthContext;
use crate::reaction::sound::utils::{save_time_settings, load_time_settings};
use crate::reaction::types::ExerciseKind;

use serde::{Serialize};

use crate::reaction::views::{BaseRoundTimer, Timer};


static DIRECTIONS_SOUNDS: LazyLock<Vec<SoundButton>> = LazyLock::new(|| {
    let style = "width: 3em; height: 3em; color: #374151;";
    vec![
        SoundButton { icon: &icondata::BsArrowUpLeft, style, path: "directions/north_west.mp3".to_string() },
        SoundButton { icon: &icondata::BsArrowUpRight, style, path: "directions/north_east.mp3".to_string() },
        SoundButton { icon: &icondata::BsArrowDownRight, style, path: "directions/south_east.mp3".to_string() },
        SoundButton { icon: &icondata::BsArrowDownLeft, style, path: "directions/south_west.mp3".to_string() },
        SoundButton { icon: &icondata::BsArrowUp, style, path: "directions/north.mp3".to_string() },
        SoundButton { icon: &icondata::BsArrowLeft, style, path: "directions/west.mp3".to_string() },
        SoundButton { icon: &icondata::BsArrowRight, style, path: "directions/east.mp3".to_string() },
        SoundButton { icon: &icondata::BsArrowDown, style, path: "directions/south.mp3".to_string() },
    ]
});

static COLORS_SOUNDS: LazyLock<Vec<SoundButton>> = LazyLock::new(|| {
    vec![
        SoundButton { icon: &icondata::BsSquareFill, style: "width: 3em; height: 3em; color: #df1010;", path: "colors/red.mp3".to_string() },
        SoundButton { icon: &icondata::BsSquareFill, style: "width: 3em; height: 3em; color: #104fe2;", path: "colors/blue.mp3".to_string() },
        SoundButton { icon: &icondata::BsSquareFill, style: "width: 3em; height: 3em; color: #0e0b0b;", path: "colors/black.mp3".to_string() },
        SoundButton { icon: &icondata::BsSquareFill, style: "width: 3em; height: 3em; color: #0e6906;", path: "colors/green.mp3".to_string() },
        SoundButton { icon: &icondata::BsSquareFill, style: "width: 3em; height: 3em; color: #d6e62f;", path: "colors/yellow.mp3".to_string() },
        SoundButton { icon: &icondata::BsSquareFill, style: "width: 3em; height: 3em; color: #827777;", path: "colors/grey.mp3".to_string() },
    ]
});

pub static DISTRACTORS_MAP: LazyLock<HashMap<&'static str, &'static [&'static str]>> =
    LazyLock::new(|| {
        HashMap::from([
            // --- Направления (DIRECTIONS_SOUNDS) ---
            ("directions/north_west.mp3", &[
                // Например: "северо-запад" -> "северо-запах", "серо-занят"
                "noise/north_westn.mp3",
            ][..]),
            ("directions/north_east.mp3", &[
                // Например: "северо-восток" -> "северо-росток", "серо-восток"
                "noise/north_eastn.mp3",
            ][..]),
            ("directions/south_east.mp3", &[
                // Например: "юго-восток" -> "юный-росток", "юго-поток"
                "noise/south_eastn.mp3",
            ][..]),
            ("directions/south_west.mp3", &[
                // Например: "юго-запад" -> "юго-запах", "юный-запад"
                "noise/south_westn.mp3",
            ][..]),
            ("directions/north.mp3", &[
                // Например: "север" -> "веер", "сквер"
                "noise/northn.mp3",
            ][..]),
            ("directions/west.mp3", &[
                // Например: "запад" -> "запах", "запас"
                "noise/westn.mp3",
            ][..]),
            ("directions/east.mp3", &[
                // Например: "восток" -> "росток", "поток"
                "noise/eastn.mp3",
            ][..]),
            ("directions/south.mp3", &[
                // Например: "юг" -> "луг", "друг"
                "noise/southn.mp3",
            ][..]),

            // --- Цвета (COLORS_SOUNDS) ---
            ("colors/red.mp3", &[
                // Например: "красный" -> "классный", "ясный"
                "noise/redn.mp3",
            ][..]),
            ("colors/blue.mp3", &[
                // Например: "синий" -> "сильный", "зимний"
                "noise/bluen.mp3",
            ][..]),
            ("colors/black.mp3", &[
                // Например: "чёрный" -> "тёртый", "горный"
                "noise/blackn.mp3",
            ][..]),
            ("colors/green.mp3", &[
                // Например: "зелёный" -> "солёный", "варёный"
                "noise/greenn.mp3",
            ][..]),
            ("colors/yellow.mp3", &[
                // Например: "жёлтый" -> "жёсткий", "шёпот"
                "noise/yellown.mp3",
            ][..]),
            ("colors/grey.mp3", &[
                // Например: "серый" -> "смелый", "целый"
                "noise/greyn.mp3",
            ][..]),
        ])
    });

#[component]
pub fn SoundTimerComponent(
    banner_zone: BannerZone, 
    timer_zone: TimerZone
) -> impl IntoView{
    let exs_type_sig = use_context::<RwSignal<ExsTypeContext>>()
        .expect("ExsTypeContext not found");
    let ExsTypeContext { on_touch, with_base:_ } = exs_type_sig.get_untracked();

    let auth_ctx = use_context::<AuthContext>().expect("AuthContext not found");
    
    let initial_base = match auth_ctx.get_user_id().and_then(|uid| load_time_settings(&uid, "sound")) {
        Some(saved) => BaseTimerContext {
            round_count: saved.round_count,
            prepare_time: saved.prepare_time,
            round_time: saved.round_time,
            rest_time: saved.rest_time,
            signal_variants: saved.signal_variants,
            signal_freq: saved.signal_freq,
            on_touch,
            view_timer: false,
        },
        None => BaseTimerContext {
            prepare_time: 5,
            round_count: 1,
            round_time: 60,
            on_touch,
            rest_time: 10,
            signal_variants: Some(0),
            signal_freq: 3.0,
            view_timer: false,
        },
    };

    let base_ctx = RwSignal::new(initial_base);
    provide_context(base_ctx);
    
    let timer_ctx = RwSignal::new(SoundTimerContext::new());
    provide_context(timer_ctx);

    view! {
        {(banner_zone.children)()}
        <Show
            when=move || {  (*base_ctx.read()).view_timer == true }
            fallback=move || view! { <SoundOptions/> }
        >
            {
                let render_timer_children = timer_zone.children.clone();
                view! {
                    <SoundTimer>
                        {render_timer_children()}
                    </SoundTimer>
                }
            }
        </Show>
    }
}

#[component]
pub fn SoundOptions() -> impl IntoView {
    let exs_type_sig = use_context::<RwSignal<ExsTypeContext>>()
    .expect("ExsTypeContext not found");
    let ExsTypeContext { on_touch, with_base } = exs_type_sig.get_untracked();

    let selected_base_exercise = RwSignal::new(Option::<UserExercise>::None);

    let timer_context = use_context::<RwSignal<SoundTimerContext>>()
        .expect("To find the count signal in context");

    let base_context = use_context::<RwSignal<BaseTimerContext>>()
        .expect("To find the count signal in context");

    base_context.write().on_touch = on_touch;

    let (category, set_category) = signal(0);
    
    let selected_signals = RwSignal::new(HashMap::<String, Option<UserExercise>>::new());

    let current_buttons = move || {
        if category.get() == 0 {
            COLORS_SOUNDS.as_slice()
        } else {
            DIRECTIONS_SOUNDS.as_slice()
        }
    };

    let validation_error = RwSignal::new(Option::<String>::None);
    let auth_ctx = use_context::<AuthContext>().expect("AuthContext not found");

    let submit = move ||{
        let is_empty = selected_signals.with_untracked(|dict| dict.is_empty());
        if is_empty {
            validation_error.set(Some("Выберите хотя бы один звуковой стимул".to_string()));
            return;
        }

        if with_base && selected_base_exercise.get_untracked().is_none() {
            validation_error.set(Some("Выберите основное движение".to_string()));
            return;
        }

        let has_missing_exercises = selected_signals.with_untracked(|dict| {
            dict.values().any(|ex| ex.is_none())
        });
        if has_missing_exercises {
            validation_error.set(Some("Укажите движение для каждого выбранного стимула".to_string()));
            return;
        }

        let is_time_valid = base_context.with_untracked(|ctx| ctx.round_time > 0 && ctx.round_count > 0);
        if !is_time_valid {
            validation_error.set(Some("Время раунда и количество раундов должны быть больше 0".to_string()));
            return;
        }

        let has_duplicates = selected_signals.with_untracked(|dict| {
            let mut seen_ids = HashSet::with_capacity(dict.len());
            for ex_opt in dict.values() {
                if let Some(ex) = ex_opt {
                    if !seen_ids.insert(ex.id) {
                        return true;
                    }
                }
            }
            false
        });

        if has_duplicates {
            validation_error.set(Some(
                "Для каждого стимула должно быть выбрано разное движение".to_string(),
            ));
            return;
        }

        validation_error.set(None);

        
        if let Some(user_id) = auth_ctx.get_user_id() {
            base_context.with_untracked(|ctx| {
                save_time_settings(&user_id, "sound", ctx);
            });
        }

        let mut noise_sounds: Vec<&'static str> = Vec::new();

        let sounds: Vec<SoundSignalItem> = selected_signals.with_untracked(|dict| {
            dict.iter()
                .map(|(k, v)| {
                    if let Some(&distractors) = DISTRACTORS_MAP.get(k.as_str()) {
                        noise_sounds.extend_from_slice(distractors);
                    }
                    SoundSignalItem {
                        sound_path: k.clone(),
                        exercise: v.clone(),
                    }
                })
                .collect()
        });

        timer_context.update(|ctx| {
            ctx.sounds = sounds;
            ctx.noise_sounds = noise_sounds;
        });
        base_context.update(|ctx| {
            ctx.view_timer = true;
        });
    }; 

    on_key_down(submit);

    view! {
        <div class="settings-grid">
            
            <CollapsiblePanel title="Задайте звуковые параметры">
                <div class="form-group">
                    <label>"Выберите категорию сигнала:"</label>
                    <select
                        class="select"
                        on:change:target=move |ev| {
                            if let Ok(val) = ev.target().value().parse::<i32>() {
                                set_category.set(val);
                                selected_signals.update(|map| map.clear());
                            }
                        }
                        prop:value=move || category.get()
                    >
                        <option value=0>"Цвета"</option>
                        <option value=1>"Направления"</option>
                    </select>
                </div>
                <div class="form-group">
                    <label>"Выбор звукового стимула:"</label>
                    <div class="choice-pill-container">
                        <For
                            each=move || current_buttons().iter()
                            key=|btn| btn.path.as_str()
                            children=move |btn| {
                                let path_for_class = btn.path.clone();
                                let path_for_click = btn.path.clone();

                                view! {
                                    <div>
                                        <button
                                            id=btn.path.clone()
                                            type="button"
                                            class="choice-pill"
                                            class:chosen=move || {
                                                selected_signals.with(|map| map.contains_key(&path_for_class))
                                            }
                                            on:click=move |_| {
                                                selected_signals.update(|map| {
                                                    if map.remove(&path_for_click).is_none() {
                                                        map.insert(path_for_click.clone(), None);
                                                    }
                                                });
                                            }
                                        >
                                            <Icon icon=*btn.icon style=btn.style />
                                        </button>
                                    </div>
                                }
                            }
                        />
                    </div>
                </div>
                <Show when=move || with_base>
                    <div class="form-group">
                        <label>"Основное движение (выполняется постоянно до сигнала)"</label>
                        <UserExerciseView
                            selected=selected_base_exercise
                            kind=ExerciseKind::Base
                        />
                    </div>
                </Show>
                <For
                    each=move || {
                        current_buttons()
                            .iter()
                            .filter(|btn| selected_signals.with(|map| map.contains_key(&btn.path)))
                            .collect::<Vec<_>>()
                    }
                    key=|btn| btn.path.as_str()
                    children=move |btn| {
                        let signal_path = btn.path.clone();

                        let selected_for_this_signal = RwSignal::new(
                            selected_signals.with_untracked(|map| {
                                map.get(&signal_path).cloned().flatten()
                            })
                        );

                        let path_for_effect = signal_path.clone();
                        Effect::new(move |_| {
                            let val = selected_for_this_signal.get();
                            selected_signals.update(|map| {
                                if let Some(entry) = map.get_mut(&path_for_effect) {
                                    *entry = val;
                                }
                            });
                        });

                        view! {
                            <SignalCollapsibleCard
                                icon=*btn.icon
                                style=btn.style
                                selected=selected_for_this_signal
                            >
                                <UserExerciseView
                                    selected=selected_for_this_signal
                                    kind=ExerciseKind::Stimulus
                                />
                            </SignalCollapsibleCard>
                        }
                    }
                />
            </CollapsiblePanel>

            <SoundComplicationsView />
            
            <CollapsiblePanel title="Задайте временные параметры">
                <div class="input-row-three">
                    <div class="form-group">
                        <label>"Время на подготовку"</label>
                        <input 
                            type="number"
                            prop:value=move || base_context.read().prepare_time
                            on:input:target=move |ev| {
                                base_context.write().prepare_time = 
                                    ev.target().value().parse::<i64>().unwrap_or(0);
                            }
                        />
                    </div>
                    <div class="form-group">
                        <label>"Количество раундов"</label>
                        <input 
                            type="number"
                            prop:value=move || base_context.read().round_count
                            on:input:target=move |ev| {
                                base_context.write().round_count = 
                                    ev.target().value().parse::<i64>().unwrap_or(0);
                            }
                        />
                    </div>
                    <div class="form-group">
                        <label>"Длительность раунда"</label>
                        <input 
                            type="number"
                            prop:value=move || base_context.read().round_time
                            on:input:target=move |ev| {
                                base_context.write().round_time = 
                                    ev.target().value().parse::<i64>().unwrap_or(0);
                            }
                        />
                    </div>
                </div>

                <div class="input-row-two">
                    <div class="form-group">
                        <label>"Отдых между раундами"</label>
                        <input 
                            type="number"
                            prop:value=move || base_context.read().rest_time
                            on:input:target=move |ev| {
                                base_context.write().rest_time = 
                                    ev.target().value().parse::<i64>().unwrap_or(0);
                            }
                        />
                    </div>
                    
                    <div class="form-group">
                        <label>"Пауза между сигналами"</label>
                        <input 
                            type="number" 
                            step="0.1" 
                            placeholder="3.0"
                            prop:value=move || base_context.read().signal_freq
                            on:input:target=move |ev| {
                                base_context.write().signal_freq = 
                                    ev.target().value().parse::<f64>().unwrap_or(0.0);
                            }
                        />
                    </div>
                </div>

                <div class="input-row-two">               
                    <div class="form-group checkbox-container">
                        <label class="checkbox-label">
                            <input
                                type="checkbox"
                                class="checkbox"
                                prop:checked=move || base_context.read().signal_variants == Some(1)
                                on:change:target=move |ev| {
                                    let is_checked = ev.target().checked();
                                    base_context.write().signal_variants = 
                                        Some(if is_checked { 1 } else { 0 });
                                }
                            />
                            "Вариативность сигнала"
                        </label>
                    </div> 
                </div>

        </CollapsiblePanel >
        
    </div>
    <div class="footer-actions" style="flex-direction: column; align-items: center; gap: 1rem;">
        <Show when=move || validation_error.get().is_some()>
            <p class="error-message">
                {move || validation_error.get().unwrap_or_default()}
            </p>
        </Show>

        <button
            type="button"
            class="btn-primary"
            on:click=move |_| submit()
        >
            "Начать"
        </button>
    </div>
}
}

#[component]
pub fn SoundTimer(children: ChildrenFn) -> impl IntoView {
    let ended = RwSignal::new(false);

    let timer_context = use_context::<RwSignal<SoundTimerContext>>()
        .expect("To find the count signal in context");
    let base_context = use_context::<RwSignal<BaseTimerContext>>()
        .expect("To find the count signal in context");
    
    let sound_callbacks = RoundCallbacks {
        on_start: Callback::new(move |_| {
            spawn_local(async move {
                #[derive(Serialize)]
                struct RoundSoundArgs {
                    options: UserOptions,
                }

                 let user_options = UserOptions { 
                    sound_part: timer_context.get_untracked(), 
                    base_part: base_context.get_untracked() 
                };

                let serializer = 
                    serde_wasm_bindgen::Serializer::new().serialize_maps_as_objects(true);
                let args = RoundSoundArgs { options: user_options }.serialize(&serializer).unwrap();

                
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
                    time_to_count=base_context.get_untracked().prepare_time
                    ended=Some(ended)
                />
            }
        >
           {
                let children = children.clone();
                view! {
                    <BaseRoundTimer
                        time_to_count=base_context.get_untracked().round_time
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

#[component]
pub fn ClickView(
    #[prop(default = "Сделал-жми!".to_string(), into)] label: String,
    #[prop(default = "circle-pulse-btn".to_string(), into)] class: String,
) -> impl IntoView {
    let draw_button = RwSignal::new(false);
    let avg_reaction_ms = RwSignal::new(Option::<u64>::None);

    Effect::new(move |_| {
            let unlisten_holder = StoredValue::new_local(Option::<js_sys::Function>::None);

            spawn_local(async move {
                let callback = Closure::wrap(Box::new(move |event_obj: JsValue| {
                    if let Ok(event) = serde_wasm_bindgen::from_value::<TauriEvent<BackendSignal>>(event_obj) {
                        match event.payload {
                            BackendSignal::WaitTouch { .. } => {
                                draw_button.set(true);
                            }
                            BackendSignal::ReactionUpdate { avg_ms, .. } => {
                                avg_reaction_ms.set(Some(avg_ms));
                            }
                            _ => {}
                        }
                    }
                }) as Box<dyn FnMut(JsValue)>);

                let unlisten_js = tauri_listen("backend-signal", callback.as_ref().unchecked_ref()).await;
                callback.forget();

                if let Ok(unlisten_fn) = unlisten_js.dyn_into::<js_sys::Function>() {
                    unlisten_holder.set_value(Some(unlisten_fn));
                }
            });

            on_cleanup(move || {
                if let Some(unlisten_fn) = unlisten_holder.get_value() {
                    let _ = unlisten_fn.call0(&JsValue::NULL);
                }
            });
    });

    let resume = move || {
            spawn_local(async move {
                if let Err(js_error) = invoke_no_args("resume_play_sound_round").await {
                    let error_msg: String = serde_wasm_bindgen::from_value(js_error)
                        .unwrap_or_else(|_| "Unknown Tauri backend error".to_string());
                    error!("{}", error_msg);
                }
            });
    };
    
    let handle_click = move || {
        if draw_button.get_untracked() {
            draw_button.set(false);
            resume();
        }
    };

    on_key_down(handle_click);

    view! {
        <div class="click-view-container">
        <Show when=move || avg_reaction_ms.get().is_some()>
            <div class="reaction-avg-badge">
                <span class="reaction-avg-title">"Ваше среднее время: "</span>
                <span class="reaction-avg-value">
                    {move || {
                        let secs = avg_reaction_ms.get().unwrap_or(0) as f64 / 1000.0;
                        format!("{:.2} с", secs)
                    }}
                </span>
            </div>
        </Show>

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
        </div>
    }
}

#[component]
pub fn MovementView() -> impl IntoView {
    let timer_context =
        use_context::<RwSignal<SoundTimerContext>>().expect("SoundTimerContext not found");

    let active_signal = RwSignal::new(Option::<(u64, String)>::None);
    let tick_counter = RwSignal::new(0_u64);

    Effect::new(move |_| {
        spawn_local(async move {
            let callback = Closure::wrap(Box::new(move |event_obj: JsValue| {
                if let Ok(event) = serde_wasm_bindgen::from_value::<TauriEvent<BackendSignal>>(event_obj) {
                    let idx = match event.payload {
                        BackendSignal::ShowMovement { idx } | BackendSignal::WaitTouch { idx } => idx,
                        _ => 0
                    };

                    let movement_name = timer_context.with_untracked(|ctx| {
                        ctx.sounds
                            .get(idx)
                            .and_then(|item| item.exercise.as_ref().map(|ex| ex.name.clone()))
                    });

                    if let Some(name) = movement_name {
                        let next_tick = tick_counter.get_untracked() + 1;
                        tick_counter.set(next_tick);
                        active_signal.set(Some((next_tick, name)));
                    } else {
                        active_signal.set(None);
                    }
                }
            }) as Box<dyn FnMut(JsValue)>);

            tauri_listen("backend-signal", callback.as_ref().unchecked_ref()).await;
            callback.forget();
        });
    });

    view! {
        <For
            each=move || active_signal.get().into_iter()
            key=|(tick, _)| *tick
            children=move |(_, name)| {
                view! {
                    <div class="active-movement-badge">
                        {name}
                    </div>
                }
            }
        />
    }
}

#[component]
pub fn SoundComplicationsView() -> impl IntoView {
    let sound_ctx = use_context::<RwSignal<SoundTimerContext>>()
        .expect("SoundTimerContext not found");

    view! {
        <CollapsiblePanel title="Усложнения" default_open=false>
            <div class="checkbox-container">
                <label class="checkbox-label">
                    <input
                        type="checkbox"
                        class="checkbox"
                        prop:checked=move || sound_ctx.with(|ctx| ctx.enable_noise)
                        on:change=move |ev| {
                            let checked = event_target_checked(&ev);
                            sound_ctx.update(|ctx| ctx.enable_noise = checked);
                        }
                    />
                    <span>"Шум (слова-ловушки, на которые не нужно реагировать)"</span>
                </label>
            </div>

            <div class="input-row-two">
                <div class="form-group">
                    <label>"Громкость сигналов"</label>
                    <select
                        class="select"
                        prop:value=move || format!("{:.2}", sound_ctx.with(|ctx| ctx.volume))
                        on:change=move |ev| {
                            if let Ok(val) = event_target_value(&ev).parse::<f32>() {
                                sound_ctx.update(|ctx| ctx.volume = val);
                            }
                        }
                    >
                        <option value="1.00">"100% (Обычная)"</option>
                        <option value="0.75">"75% (Тише)"</option>
                        <option value="0.50">"50% (Тихо)"</option>
                        <option value="0.25">"25% (Очень тихо)"</option>
                        <option value="0.10">"10% (Едва слышно)"</option>
                    </select>
                </div>
            </div>
        </CollapsiblePanel>
    }
}
