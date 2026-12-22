use crate::{
    app::{pages::create_committee::Committee, routes::COMMITTEE},
    server::route,
};
use leptos::prelude::*;
use leptos_router::components::A;
use stylance::import_style;

import_style!(style, "finish_btn.module.scss");

/// A button to route to the committee page
#[component]
pub fn Button(form_is_valid: ReadSignal<bool>, committee: Committee) -> impl IntoView {
    let (route, set_route) = signal(String::new());

    Effect::new(move |_| {
        let template = committee.template();
        let name = committee.name();
        let topic = committee.topic();
        let conference = committee.conference();

        set_route.set(route::generate(&template, &name, &topic, &conference).unwrap_or_default());
    });

    view! {
        <A href={move || format!("{COMMITTEE}/{}", route.get())}>
            <button class="tooltip" disabled=move || form_is_valid.get()>
                "Finish"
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
                </svg>
                <span class="tooltip-text">"Go to committee page"</span>
            </button>
        </A>
    }
}
