use crate::{
    app::components::{home::create_committee_btn, theme_picker::ThemePicker},
    app::themes::Themes,
};
use leptos::prelude::*;
use stylance::import_style;

import_style!(style, "home.module.scss");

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

                <h5 class=style::sub_header>
                    "The collaborative browser-based Model UN committee management app but better"
                </h5>

                <h5 class=style::sub_header>"but better"</h5>

                <div class=format!("buttons {}", style::create_committee_btn)>
                    <create_committee_btn::Button />
                </div>

            </div>

            <ThemePicker theme=theme />

        </ErrorBoundary>
    }
}
