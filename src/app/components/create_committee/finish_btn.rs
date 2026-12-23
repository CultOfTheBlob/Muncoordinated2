use crate::{
    app::{pages::create_committee::Committee, routes::COMMITTEE},
    server::committee::CreateCommittee,
};
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use stylance::import_style;

import_style!(style, "finish_btn.module.scss");

/// A button to route to the committee page
#[component]
pub fn Button(form_is_valid: ReadSignal<bool>, committee: Committee) -> impl IntoView {
    let generate = ServerAction::<CreateCommittee>::new();
    let navigate = use_navigate();

    Effect::new(move |_| {
        if let Some(Ok(path)) = generate.value().get() {
            navigate(&format!("{COMMITTEE}/{path}"), Default::default());
        }
    });

    view! {
        <button
            class="tooltip"
            disabled=move || form_is_valid.get() || generate.pending().get()
            on:click=move |_| {
                generate
                    .dispatch(CreateCommittee {
                        committee_info: committee.clone().into(),
                    });
            }
        >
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
    }
}
