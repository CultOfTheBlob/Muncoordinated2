//!  Muncoordinated, but better.

use crate::{
    pages::{create_committee::CreateCommittee, home::Home, not_found::NotFound},
    routes::{CREATE_COMMITTEE, HOME},
    themes::Themes,
};
use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::{StaticSegment, components::*};

mod components;
mod pages;
mod routes;
pub mod themes;

/// An app router which renders the homepage and handles 404's
#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    let theme = RwSignal::new(Themes::default());

    view! {
        <Html attr:lang="en" attr:dir="ltr" attr:data-theme=move || theme.get().to_string() />

        <Title text="Welcome to Leptos CSR" />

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
