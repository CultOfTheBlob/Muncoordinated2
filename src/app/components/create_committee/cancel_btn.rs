use crate::app::routes::HOME;
use leptos::prelude::*;
use leptos_router::components::A;
use stylance::import_style;

import_style!(style, "cancel_btn.module.scss");

/// A button to route back to the home page
#[component]
pub fn Button() -> impl IntoView {
    view! {
        <A href=HOME>
            <button class=format!("tooltip {}", style::btn)>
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
                    <path d="M19 12H5" />
                    <path d="m12 19-7-7 7-7" />
                </svg>
                "Cancel"
                <span class="tooltip-text">"Return to home page"</span>
            </button>
        </A>
    }
}
