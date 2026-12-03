use leptos::ev;
use leptos::prelude::*;

/// Input for the committee topic
/// Optional
#[component]
pub fn Input(topic: ReadSignal<String>, set_topic: WriteSignal<String>) -> impl IntoView {
    view! {
        <div class="field">
            <label for="topic-input">"Topic:"</label>

            <input
                id="topic-input"
                type="text"
                placeholder="Committee Topic"

                prop:value=topic

                on:input=move |ev: ev::Event| {
                    set_topic.set(event_target_value(&ev));
                }
            />
        </div>
    }
}
