use crate::routes::COMMITTEE;
use leptos::prelude::*;
use leptos_router::components::A;

/// A button to route to the committee page
#[component]
pub fn Button(form_is_valid: RwSignal<bool>) -> impl IntoView {
    view! {
        <A href=COMMITTEE>
            <button class="tooltip" disabled=move || form_is_valid.get()>
                "Finish"
                <svg
                    class="finish-arrow"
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
                </svg>
                <span class="tooltip-text">"Go to committee page"</span>
            </button>
        </A>
    }
}
