use crate::components::{
    combobox::ComboBox,
    create_committee::{cancel_btn, conference_input, finish_btn, name_input, topic_input},
};
use leptos::prelude::*;

/// Committee Creation Page
#[component]
pub fn CreateCommittee() -> impl IntoView {
    let selected = RwSignal::new(None::<String>);
    let frameworks = vec![
        String::from("African Union"),
        String::from("Association of Southeast Asian Nations"),
        String::from("BRICS"),
        String::from("European Union"),
        String::from("G20"),
        String::from("North Atlantic Treaty Organization"),
        String::from("UN Security Council"),
    ];

    view! {
        <ErrorBoundary fallback=|errors| {
            view! {
                <h1>"Uh oh! Something went wrong!"</h1>

                <p>"Errors: "</p>
                <ul>
                    {move || {
                        errors
                            .get()
                            .into_iter()
                            .map(|(_, e)| view! { <li>{e.to_string()}</li> })
                            .collect_view()
                    }}

                </ul>
            }
        }>

            <div class="container" style="justify-content: start;">

                <h1>"Muncoordinated 2"</h1>

                <div class="create-committee-fields-container">
                    <ComboBox
                        options=frameworks
                        selected=selected
                        label="Template:"
                        placeholder="Template to skip manual member creation (optional)"
                    />

                    <name_input::Input />
                    <topic_input::Input />
                    <conference_input::Input />

                    <div class="create-buttons-fields-container">
                        <cancel_btn::Button />
                        <finish_btn::Button />
                    </div>
                </div>

            </div>
        </ErrorBoundary>
    }
}
