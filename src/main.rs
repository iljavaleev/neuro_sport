use leptos::{prelude::*};
use neuro_sport_ui::{
    navbar::Navbar, 
    reaction::{DoBySignal, SoundTouchReaction},
    auth::{Login, Register, AuthContext},
    main_page::MainPage,
    reaction::types::{UserExerciseContext},
    reaction::sound::types::{ExsTypeContext}
};
use leptos_router::{path, components::{Router, Routes, Route, Outlet, ParentRoute}};
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::NavigateOptions;


#[component]
pub fn AppLayout(children: ChildrenFn) -> impl IntoView {
    let auth = use_context::<AuthContext>()
        .expect("AuthContext должен быть предоставлен на уровне выше");
    
    let user_ex_ctx = UserExerciseContext::new();
    provide_context(user_ex_ctx);
    
    let navigate = use_navigate();
    let loc = use_location();

    Effect::new(move |_| {
        if !auth.is_authenticated() {
            let current_path = loc.pathname.get_untracked();
            
            let login_url = if current_path != "/" && current_path != "/login" {
                format!("/login?redirect={}", current_path)
            } else {
                "/login".to_string()
            };

            navigate(&login_url, NavigateOptions::default());
        }
    });

    Effect::new(move |_| {
        match auth.get_user_id() {
            Some(uid) => user_ex_ctx.load_for_user(uid),
            None => user_ex_ctx.clear(),
        }
    });

    Effect::new(move |_| {
        let handle = set_interval_with_handle(move || {
            if !auth.is_authenticated() {
                log::info!("Сессия истекла по фоновому таймеру");
            }
        }, std::time::Duration::from_secs(60));

        on_cleanup(move || {
            if let Ok(h) = handle {
                h.clear();
            }
        });
    });
    let children_fn = move || children();
    view! {
        <Show
            when=move || auth.session.get().is_some()
            fallback=move || view! { <div class="loading-placeholder">"Ожидание авторизации..."</div> }
        >
            {children_fn()}
        </Show>
    }
}


#[component]
fn App() -> impl IntoView{
    let context = AuthContext { session: RwSignal::new(None) };
    context.try_auto_login();

    provide_context(context);
    
    let exs_type_ctx = RwSignal::new(ExsTypeContext::default());
    provide_context(exs_type_ctx);

    view! {
        <div class="app-container">
            <Router>
                <Navbar/>
                <main class="main-content">
                    <Routes fallback=|| "Not found.">
                        <Route path=path!("/") view=MainPage/>
                        <Route path=path!("/register") view=Register/>
                        <Route path=path!("/login") view=Login/>    
                        <ParentRoute path=path!("")  view=|| view! { <AppLayout> <Outlet/> </AppLayout> }>
                            <Route path=path!("/DoBySignal") view=DoBySignal/>
                            <Route path=path!("/SoundTouchReaction") view=SoundTouchReaction/>
                        </ParentRoute>
                        <Route path=path!("/*any") view=|| view! { <h1>"Not Found"</h1> }/>
                    </Routes>
                </main>
            </Router>
        </div>
    }
} 

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
