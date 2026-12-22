use crate::{
    app::components::{
        combo_box::ComboBox,
        create_committee::{cancel_btn, conference_input, finish_btn, name_input, topic_input},
        theme_picker::ThemePicker,
    },
    app::pages::create_committee::templates::TEMPLATES,
    app::themes::Themes,
};
use leptos::prelude::*;
use stylance::import_style;

pub mod route;
mod templates;

import_style!(style, "create_committee.module.scss");

/// Committee Creation Page
#[component]
pub fn CreateCommittee(theme: RwSignal<Themes>) -> impl IntoView {
    let (name, set_name) = signal(String::new());
    let (topic, set_topic) = signal(String::new());
    let (conference, set_conference) = signal(String::new());

    let form_is_valid = RwSignal::new(true);
    Effect::new(move |_| form_is_valid.set(name_input::validate(&name)));

    let templates = TEMPLATES.iter().map(ToString::to_string).collect();

    let template = RwSignal::new(None::<String>);
    Effect::new(move |_| {
        if let Some(selected) = template.get() {
            set_name.set(selected);
        }
    });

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

                <div class=style::layout>

                    <div class=style::fields_container>
                        <ComboBox
                            options=templates
                            selected=template
                            label="Template:"
                            placeholder="Template to skip manual member creation (optional)"
                        />

                        <name_input::Input name=name set_name=set_name />
                        <topic_input::Input topic=topic set_topic=set_topic />
                        <conference_input::Input
                            conference=conference
                            set_conference=set_conference
                        />

                        <div class=style::buttons_container>
                            <cancel_btn::Button />
                            <finish_btn::Button
                                form_is_valid=form_is_valid.read_only()
                                committee=Committee::new(template, name, topic, conference)
                            />
                        </div>
                    </div>

                    <div class=style::template_info_container>
                        <div class=style::template_info_scroll>
                            {move || templates::get_speaker_list(
                                template.get().unwrap_or_default(),
                            )}
                        </div>
                    </div>

                </div>
            </div>

            <ThemePicker theme=theme />

        </ErrorBoundary>
    }
}

pub struct Committee {
    template: ReadSignal<Option<String>>,
    name: ReadSignal<String>,
    topic: ReadSignal<String>,
    conference: ReadSignal<String>,
}

impl Committee {
    pub fn new(
        template: RwSignal<Option<String>>,
        name: ReadSignal<String>,
        topic: ReadSignal<String>,
        conference: ReadSignal<String>,
    ) -> Committee {
        let template = template.read_only();

        Committee {
            template,
            name,
            topic,
            conference,
        }
    }

    pub fn template(&self) -> String {
        self.template.get().unwrap_or_default()
    }
    pub fn name(&self) -> String {
        self.name.get()
    }
    pub fn topic(&self) -> String {
        self.topic.get()
    }
    pub fn conference(&self) -> String {
        self.conference.get()
    }
}
