use leptos::ev;
use leptos::prelude::*;

/// Input for the conference name
/// Optional
#[component]
pub fn Input(conference: ReadSignal<String>, set_conference: WriteSignal<String>) -> impl IntoView {
    view! {
        <div class="field">
            <label for="conference-input">"Conference:"</label>

            <input
                id="conference-input"
                type="text"
                placeholder="Conference Name"

                prop:value=conference

                on:input=move |ev: ev::Event| {
                    set_conference.set(event_target_value(&ev));
                }
            />
        </div>
    }
}
