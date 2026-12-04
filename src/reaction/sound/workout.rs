use leptos::{prelude::*};
use crate::reaction::SoundTimerComponent;
use crate::reaction::exercises::{ExerciseBanner, ExerciseId};
use crate::reaction::sound::view::{MovementView};
use crate::reaction::sound::types::{BannerZone, TimerZone};


#[component]
pub fn DoBySignal() -> impl IntoView{
    view! {
        <SoundTimerComponent on_touch=false>
            <BannerZone slot:banner_zone>
                <ExerciseBanner exercise_id=ExerciseId::DoBySignal />
            </BannerZone>

            <TimerZone slot:timer_zone>
                <MovementView />
            </TimerZone>
        </SoundTimerComponent>
    }
}

