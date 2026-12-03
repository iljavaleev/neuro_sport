use leptos::{prelude::*};
use crate::reaction::SoundTimer;
use crate::reaction::types::{SoundButton, TimerContext, UserOptions, UserExercise};
use leptos_icons::{Icon};
use std::sync::LazyLock;
use std::collections::HashMap;
use crate::utils::on_key_down;
use crate::reaction::views::UserExerciseView;
use leptos::logging::error;
use crate::view::{CollapsiblePanel, SignalCollapsibleCard};
use crate::reaction::sound::types::SoundSignalItem;
use crate::reaction::sound::types::{BackendSignal, TauriEvent, BannerZone, TimerZone};
use crate::reaction::utils::{tauri_listen};
use wasm_bindgen::{prelude::*, JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;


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


#[component]
pub fn SoundTimerComponent(
    banner_zone: BannerZone, 
    timer_zone: TimerZone,
    on_touch: bool) -> impl IntoView{
    let timer_context = TimerContext{
        user_options: UserOptions::new(),
        view_timer: false,
    };
    
    let timer_context_signal = RwSignal::new(timer_context);
    provide_context(timer_context_signal);

    view! {
        {(banner_zone.children)()}
        <Show
            when=move || {  (*timer_context_signal.read()).view_timer == true }
            fallback=move || view! { <SoundOptions on_touch=on_touch/> }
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
pub fn SoundOptions(on_touch: bool) -> impl IntoView {
    let timer_context = use_context::<RwSignal<TimerContext>>()
        .expect("To find the count signal in context");

    timer_context.write().user_options.on_touch = on_touch;

    let (category, set_category) = signal(0);
    
    let selected_signals = RwSignal::new(HashMap::<String, Option<UserExercise>>::new());

    let current_buttons = move || {
        if category.get() == 0 {
            COLORS_SOUNDS.as_slice()
        } else {
            DIRECTIONS_SOUNDS.as_slice()
        }
    };

    let submit = move ||{
        let sounds: Vec<SoundSignalItem> = selected_signals.with_untracked(|dict| {
            dict.iter()
                .map(|(k, v)| SoundSignalItem {
                    sound_path: k.clone(),
                    exercise: v.clone(),
                })
                .collect()
        });

        timer_context.update(|ctx| {
            ctx.user_options.sounds = sounds;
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
                                />
                            </SignalCollapsibleCard>
                        }
                    }
                />
            </CollapsiblePanel>
            
            <CollapsiblePanel title="Задайте временные параметры">
                <div class="input-row-three">
                    <div class="form-group">
                        <label>"Время на подготовку"</label>
                        <input 
                            type="number"
                            prop:value=move || timer_context.read().user_options.prepare_time
                            on:input:target=move |ev| {
                                timer_context.write().user_options.prepare_time = 
                                    ev.target().value().parse::<i64>().unwrap_or(0);
                            }
                        />
                    </div>
                    <div class="form-group">
                        <label>"Количество раундов"</label>
                        <input 
                            type="number"
                            prop:value=move || timer_context.read().user_options.round_count
                            on:input:target=move |ev| {
                                timer_context.write().user_options.round_count = 
                                    ev.target().value().parse::<i64>().unwrap_or(0);
                            }
                        />
                    </div>
                    <div class="form-group">
                        <label>"Длительность раунда"</label>
                        <input 
                            type="number"
                            prop:value=move || timer_context.read().user_options.round_time
                            on:input:target=move |ev| {
                                timer_context.write().user_options.round_time = 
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
                            prop:value=move || timer_context.read().user_options.rest_time
                            on:input:target=move |ev| {
                                timer_context.write().user_options.rest_time = 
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
                            prop:value=move || timer_context.read().user_options.signal_freq
                            on:input:target=move |ev| {
                                timer_context.write().user_options.signal_freq = 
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
                                prop:checked=move || timer_context.read().user_options.signal_variants == Some(1)
                                on:change:target=move |ev| {
                                    let is_checked = ev.target().checked();
                                    timer_context.write().user_options.signal_variants = 
                                        Some(if is_checked { 1 } else { 0 });
                                }
                            />
                            "Вариативность сигнала"
                        </label>
                    </div> 
                </div>

        </CollapsiblePanel >
        
    </div>
    <div class="footer-actions">
        <button 
            type="button"
            class="btn-primary" 
            on:click=move |ev| {
                ev.prevent_default();
                submit()
            }
        >
            "Начать"
        </button>
    </div>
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

    let active_signal = RwSignal::new(Option::<(u64, String)>::None);
    let tick_counter = RwSignal::new(0_u64);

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
