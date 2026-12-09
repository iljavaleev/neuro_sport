use leptos::{prelude::*};
use crate::reaction::SoundTimerComponent;
use crate::reaction::exercises::{ExerciseBanner, ExerciseId};
use crate::reaction::sound::view::{MovementView, ClickView};
use crate::reaction::sound::types::{BannerZone, TimerZone, ExsTypeContext};


#[component]
pub fn DoBySignal() -> impl IntoView{
    let ctx = use_context::<RwSignal<ExsTypeContext>>()
    .expect("SoundTimerContext not found");

    ctx.update(|data| {
        data.on_touch = false;
        data.with_base = false
}   );
    

    view! {
        <SoundTimerComponent>
            <BannerZone slot:banner_zone>
                <ExerciseBanner exercise_id=ExerciseId::DoBySignal />
            </BannerZone>

            <TimerZone slot:timer_zone>
                <MovementView />
            </TimerZone>
        </SoundTimerComponent>
    }
}

#[component]
pub fn SoundTouchReaction() -> impl IntoView{
    let ctx = use_context::<RwSignal<ExsTypeContext>>()
    .expect("SoundTimerContext not found");

    ctx.update(|data| {
        data.on_touch = true;
        data.with_base = true
}   );
    view! {
        <SoundTimerComponent>
            <BannerZone slot:banner_zone>
                <ExerciseBanner exercise_id=ExerciseId::SoundTouchReaction />
            </BannerZone>

            <TimerZone slot:timer_zone>
                <ClickView />
            </TimerZone>
        </SoundTimerComponent>
    }
}