use crate::app::routes::CREATE_COMMITTEE;
use leptos::prelude::*;
use leptos_router::components::A;
use stylance::import_style;

import_style!(style, "create_committee_btn.module.scss");

/// A button to route to the committee creation page
#[component]
pub fn Button() -> impl IntoView {
    view! {
        <A href=CREATE_COMMITTEE>
            <button class="tooltip">
                "Create Committee"
                <svg
                    class=style::arrow
                    width="16"
                    height="16"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                >
                    <path d="M5 12h14" />
                    <path d="m12 5 7 7-7 7" />
                </svg> <span class="tooltip-text">"Go to committee creation page"</span>
            </button>
        </A>
    }
}
