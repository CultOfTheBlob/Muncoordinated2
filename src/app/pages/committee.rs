use crate::{
    app::{components::theme_picker::ThemePicker, themes::Themes},
    server::committee::get_committee,
};
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

/// Committee Creation Page
#[component]
pub fn Committee(theme: RwSignal<Themes>) -> impl IntoView {
    let params = use_params_map();

    let committee_name = Resource::new(
        move || params.read().get("route").unwrap_or_default(),
        get_committee,
    );

    view! {
        <ErrorBoundary fallback=|errors| {
            view! {
                <h1>"Uh oh! Something went wrong!"</h1>

                <p>"Errors: "</p>
                <ul>
                    {move || {
                        errors
                            .get()
                            .into_iter()
                            .map(|(_, e)| view! { <li>{e.to_string()}</li> })
                            .collect_view()
                    }}

                </ul>
            }
        }>
            <Suspense fallback=|| {
                "Loading..."
            }>
                {move || Suspend::new(async move {
                    match committee_name.await {
                        Ok(name) => {
                            view! {
                                <div class="container" style="justify-content: start;">
                                    <h1>{name}</h1>
                                </div>

                                <ThemePicker theme=theme />
                            }
                                .into_any()
                        }
                        Err(e) => {

                            view! { <p>{e.to_string()}</p> }
                                .into_any()
                        }
                    }
                })}
            </Suspense>

        </ErrorBoundary>
    }
}
