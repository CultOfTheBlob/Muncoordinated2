//! Frontend application structure

use crate::{
    app::pages::{create_committee::CreateCommittee, home::Home, not_found::NotFound},
    app::routes::{CREATE_COMMITTEE, HOME},
    app::themes::Themes,
};
use leptos::prelude::*;
use leptos_meta::*;
use leptos_meta::{MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::{
    StaticSegment,
    components::{Route, Router, Routes},
};

mod components;
mod pages;
mod routes;
mod themes;

/// Application shell
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone() />
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

/// Manages routing and application setup
#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    let theme = RwSignal::new(Themes::default());

    view! {
        <Stylesheet id="leptos" href="/pkg/muncoordinated2.css"/>

        <Html attr:lang="en" attr:dir="ltr" attr:data-theme=move || theme.get().to_string() />

        <Title text="Muncoordinated2" />

        <Meta charset="UTF-8" />
        <Meta name="viewport" content="width=device-width, initial-scale=1.0" />

        <Router>
            <Routes fallback=|| NotFound>
                <Route path=StaticSegment(HOME) view=move || view! { <Home theme=theme /> } />
                <Route
                    path=StaticSegment(CREATE_COMMITTEE)
                    view=move || view! { <CreateCommittee theme=theme /> }
                />
            </Routes>
        </Router>
    }
}
