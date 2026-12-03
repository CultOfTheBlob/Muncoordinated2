use leptos::ev;
use leptos::prelude::*;

/// Input for the committee name
/// Required
#[component]
pub fn Input(name: ReadSignal<String>, set_name: WriteSignal<String>) -> impl IntoView {
    let (touched, set_touched) = signal(false);
    let is_error = Memo::new(move |_| touched.get() && validate(&name));

    view! {
        <div class="field">
            <label for="name-input" class:is-error=move || is_error.get()>
                "Name:"
            </label>

            <input
                id="name-input"
                type="text"
                placeholder="Committee Name"

                class:is-error=move || is_error.get()
                prop:value=name

                on:input=move |ev: ev::Event| {
                    set_name.set(event_target_value(&ev));
                }
                on:blur=move |_| {
                    set_touched.set(true);
                }
            />
        </div>
    }
}

pub fn validate(name: &ReadSignal<String>) -> bool {
    name.get().trim().is_empty()
}
