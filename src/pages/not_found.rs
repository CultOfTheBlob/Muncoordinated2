use leptos::prelude::*;
use stylance::import_style;

import_style!(style, "not_found.module.scss");

/// 404 Not Found Page
#[component]
pub fn NotFound() -> impl IntoView {
    view! { <h1>"Uh oh!" <br /> "We couldn't find that page!"</h1> }
}
