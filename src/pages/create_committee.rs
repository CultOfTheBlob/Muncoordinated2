use crate::components::{
    combobox::ComboBox,
    create_committee::{cancel_btn, conference_input, finish_btn, name_input, topic_input},
};
use leptos::prelude::*;

/// Committee Creation Page
#[component]
pub fn CreateCommittee() -> impl IntoView {
    let (name, set_name) = signal(String::new());
    let (topic, set_topic) = signal(String::new());
    let (conference, set_conference) = signal(String::new());

    let form_is_valid = RwSignal::new(false);
    Effect::new(move |_| form_is_valid.set(name_input::validate(&name)));

    let templates = [
        "African Union",
        "Association of Southeast Asian Nations",
        "BRICS",
        "European Union",
        "G20",
        "North Atlantic Treaty Organization",
        "UN Security Council",
    ]
    .iter()
    .map(ToString::to_string)
    .collect();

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

                <div class="create-committee-layout">

                    <div class="create-committee-fields-container">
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

                        <div class="create-buttons-fields-container">
                            <cancel_btn::Button />
                            <finish_btn::Button form_is_valid=form_is_valid />
                        </div>
                    </div>

                    <div class="create-committee-template-info-container">
                        <div class="create-committee-template-info-scroll">
                            {move || get_speaker_list(template.get().unwrap_or_default())}
                        </div>
                    </div>

                </div>
            </div>
        </ErrorBoundary>
    }
}

fn get_speaker_list(template: String) -> impl IntoView {
    let get_members = |template: &str| -> Option<&'static [&'static str]> {
        match template {
            "African Union" => Some(&[
                "🇩🇿 Algeria",
                "🇦🇴 Angola",
                "🇧🇯 Benin",
                "🇧🇼 Botswana",
                "🇧🇫 Burkina Faso",
                "🇧🇮 Burundi",
                "🇨🇲 Cameroon",
                "🇨🇻 Cabo Verde",
                "🇨🇫 Central African Republic",
                "🇹🇩 Chad",
                "🇰🇲 Comoros",
                "🇨🇩 Democratic Republic of the Congo",
                "🇨🇬 Republic of the Congo",
                "🇨🇮 Côte d'Ivoire",
                "🇩🇯 Djibouti",
                "🇪🇬 Egypt",
                "🇬🇶 Equatorial Guinea",
                "🇪🇷 Eritrea",
                "🇸🇿 Eswatini",
                "🇪🇹 Ethiopia",
                "🇬🇦 Gabon",
                "🇬🇲 Gambia",
                "🇬🇭 Ghana",
                "🇬🇳 Guinea",
                "🇬🇼 Guinea-Bissau",
                "🇰🇪 Kenya",
                "🇱🇸 Lesotho",
                "🇱🇷 Liberia",
                "🇱🇾 Libya",
                "🇲🇬 Madagascar",
                "🇲🇼 Malawi",
                "🇲🇱 Mali",
                "🇲🇷 Mauritania",
                "🇲🇺 Mauritius",
                "🇲🇦 Morocco",
                "🇲🇿 Mozambique",
                "🇳🇦 Namibia",
                "🇳🇪 Niger",
                "🇳🇬 Nigeria",
                "🇷🇼 Rwanda",
                "🇸🇹 Sao Tome and Principe",
                "🇸🇳 Senegal",
                "🇸🇨 Seychelles",
                "🇸🇱 Sierra Leone",
                "🇸🇴 Somalia",
                "🇿🇦 South Africa",
                "🇸🇸 South Sudan",
                "🇸🇩 Sudan",
                "🇹🇿 United Republic of Tanzania",
                "🇹🇬 Togo",
                "🇹🇳 Tunisia",
                "🇺🇬 Uganda",
                "🇪🇭 Western Sahara",
                "🇿🇲 Zambia",
                "🇿🇼 Zimbabwe",
            ]),
            "Association of Southeast Asian Nations" => Some(&[
                "🇧🇳 Brunei Darussalam",
                "🇰🇭 Cambodia",
                "🇮🇩 Indonesia",
                "🇱🇦 Lao People's Democratic Republic",
                "🇲🇾 Malaysia",
                "🇲🇲 Myanmar",
                "🇵🇭 Philippines",
                "🇸🇬 Singapore",
                "🇹🇭 Thailand",
                "🇹🇱 Timor-Leste",
                "🇻🇳 Viet Nam",
            ]),
            "BRICS" => Some(&[
                "🇧🇷 Brazil",
                "🇨🇳 China",
                "🇪🇬 Egypt",
                "🇪🇹 Ethiopia",
                "🇮🇳 India",
                "🇮🇩 Indonesia",
                "🇮🇷 Iran (Islamic Republic of)",
                "🇷🇺 Russian Federation",
                "🇸🇦 Saudi Arabia",
                "🇿🇦 South Africa",
                "🇦🇪 United Arab Emirates",
            ]),
            "European Union" => Some(&[
                "🇦🇹 Austria",
                "🇧🇪 Belgium",
                "🇧🇬 Bulgaria",
                "🇭🇷 Croatia",
                "🇨🇾 Cyprus",
                "🇨🇿 Czechia",
                "🇩🇰 Denmark",
                "🇪🇪 Estonia",
                "🇫🇮 Finland",
                "🇫🇷 France",
                "🇩🇪 Germany",
                "🇬🇷 Greece",
                "🇭🇺 Hungary",
                "🇮🇪 Ireland",
                "🇮🇹 Italy",
                "🇱🇻 Latvia",
                "🇱🇹 Lithuania",
                "🇱🇺 Luxembourg",
                "🇲🇹 Malta",
                "🇳🇱 Netherlands",
                "🇵🇱 Poland",
                "🇵🇹 Portugal",
                "🇷🇴 Romania",
                "🇸🇰 Slovakia",
                "🇸🇮 Slovenia",
                "🇪🇸 Spain",
                "🇸🇪 Sweden",
            ]),
            "G20" => Some(&[
                "🌍 African Union",
                "🇦🇷 Argentina",
                "🇦🇺 Australia",
                "🇧🇷 Brazil",
                "🇨🇦 Canada",
                "🇨🇳 China",
                "🇪🇺 European Union",
                "🇫🇷 France",
                "🇩🇪 Germany",
                "🇮🇳 India",
                "🇮🇩 Indonesia",
                "🇮🇹 Italy",
                "🇯🇵 Japan",
                "🇲🇽 Mexico",
                "🇷🇺 Russian Federation",
                "🇸🇦 Saudi Arabia",
                "🇿🇦 South Africa",
                "🇰🇷 Republic of Korea",
                "🇹🇷 Türkiye",
                "🇬🇧 United Kingdom",
                "🇺🇸 United States of America",
            ]),
            "North Atlantic Treaty Organization" => Some(&[
                "🇦🇱 Albania",
                "🇧🇪 Belgium",
                "🇧🇬 Bulgaria",
                "🇨🇦 Canada",
                "🇭🇷 Croatia",
                "🇨🇿 Czechia",
                "🇩🇰 Denmark",
                "🇬🇧 United Kingdom",
                "🇪🇪 Estonia",
                "🇫🇮 Finland",
                "🇫🇷 France",
                "🇩🇪 Germany",
                "🇬🇷 Greece",
                "🇭🇺 Hungary",
                "🇮🇸 Iceland",
                "🇮🇹 Italy",
                "🇱🇻 Latvia",
                "🇱🇹 Lithuania",
                "🇱🇺 Luxembourg",
                "🇲🇰 North Macedonia",
                "🇲🇪 Montenegro",
                "🇳🇱 Netherlands",
                "🇳🇴 Norway",
                "🇵🇱 Poland",
                "🇵🇹 Portugal",
                "🇷🇴 Romania",
                "🇸🇰 Slovakia",
                "🇸🇮 Slovenia",
                "🇪🇸 Spain",
                "🇸🇪 Sweden",
                "🇹🇷 Türkiye",
                "🇺🇸 United States of America",
            ]),
            "UN Security Council" => Some(&[
                "🇧🇭 Bahrain",
                "🇨🇳 China",
                "🇨🇴 Colombia",
                "🇨🇩 Democratic Republic of the Congo",
                "🇩🇰 Denmark",
                "🇫🇷 France",
                "🇬🇷 Greece",
                "🇱🇻 Latvia",
                "🇱🇷 Liberia",
                "🇵🇰 Pakistan",
                "🇵🇦 Panama",
                "🇷🇺 Russian Federation",
                "🇸🇴 Somalia",
                "🇬🇧 United Kingdom",
                "🇺🇸 United States of America",
            ]),
            _ => None,
        }
    };

    match get_members(&template) {
        Some(members) => members
            .iter()
            .map(|&name| view! { <p>{name}</p> })
            .collect_view()
            .into_any(),

        None => view! {
            <p style="color: var(--foreground-dark);">
                "Select a template to see which members will be added"
            </p>
        }
        .into_any(),
    }
}
