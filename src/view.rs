use leptos::prelude::*;
use leptos_icons::Icon;
use crate::reaction::types::UserExercise;

#[component]
pub fn CollapsiblePanel(
    #[prop(into)] title: String,
    #[prop(default = true)] default_open: bool,
    children: ChildrenFn,
) -> impl IntoView {
    let (is_open, set_open) = signal(default_open);

    view! {
        <div class="panel-card">
            <div class="panel-card-header">
                <h2>{title}</h2>
                <button
                    type="button"
                    class="banner-ctrl-btn ms-auto"
                    on:click=move |_| set_open.update(|v| *v = !*v)
                >
                    {move || if is_open.get() { "Свернуть" } else { "Развернуть" }}
                </button>
            </div>

            <Show when=move || is_open.get()>
                <div class="panel-card-body">
                    {children()}
                </div>
            </Show>
        </div>
    }
}


#[component]
pub fn SignalCollapsibleCard(
    icon: icondata::Icon,
    style: &'static str,
    selected: RwSignal<Option<UserExercise>>,
    #[prop(default = true)] default_open: bool,
    children: ChildrenFn,
) -> impl IntoView {
    let (is_open, set_open) = signal(default_open);

    view! {
        <div class="signal-exercise-card">
            <div class="signal-exercise-header">
                <span class="signal-badge">
                    <Icon icon=icon style=style />
                </span>
                <span class="signal-exercise-title">
                    "Движение для этого сигнала:"
                    {move || selected.get().map(|ex| format!(" {}", ex.name))}
                </span>
                <button
                    type="button"
                    class="banner-ctrl-btn ms-auto"
                    on:click=move |_| set_open.update(|v| *v = !*v)
                >
                    {move || if is_open.get() { "Свернуть" } else { "Развернуть" }}
                </button>
            </div>

            <Show when=move || is_open.get()>
                <div class="signal-exercise-body">
                    {children()}
                </div>
            </Show>
        </div>
    }
}