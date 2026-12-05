use crate::{
    components::{home::create_committee_btn, theme_picker::ThemePicker},
    themes::Themes,
};
use leptos::prelude::*;

/// Default Home Page
#[component]
pub fn Home(theme: RwSignal<Themes>) -> impl IntoView {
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

            <div class="container" style="gap: 0.1rem;">

                <h1>"Muncoordinated 2"</h1>

                <h5 class="sub-header">
                    "The collaborative browser-based Model UN committee management app but better"
                </h5>

                <h5 class="sub-header">"but better"</h5>

                <div class="buttons create-committee-button">
                    <create_committee_btn::Button />
                </div>

            </div>

            <ThemePicker theme=theme />

        </ErrorBoundary>
    }
}
