use leptos::ev;
use leptos::prelude::*;

/// Input for the committee name
/// Required
#[component]
pub fn Input() -> impl IntoView {
    let (name, set_name) = signal(String::new());
    let (touched, set_touched) = signal(false);
    let is_error = Memo::new(move |_| touched.get() && name.get().trim().is_empty());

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
