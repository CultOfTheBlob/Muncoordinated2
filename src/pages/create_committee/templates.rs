use leptos::prelude::*;

pub const TEMPLATES: &[&str] = &[
    "African Union",
    "Association of Southeast Asian Nations",
    "BRICS",
    "European Union",
    "G20",
    "North Atlantic Treaty Organization",
    "UN Security Council",
];

pub fn get_speaker_list(template: String) -> impl IntoView {
    match get_members(&template) {
        Some(members) => members
            .iter()
            .map(|name| view! { <p>{name.clone()}</p> })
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

fn get_members(template: &str) -> Option<Vec<String>> {
    get_member_names(template)
        .zip(get_member_flags(template))
        .map(|(names, flags)| {
            names
                .iter()
                .zip(flags.iter())
                .map(|(n, f)| format!("{f} {n}"))
                .collect()
        })
}

fn get_member_names(template: &str) -> Option<&'static [&'static str]> {
    match template {
        "African Union" => Some(&[
            "Algeria",
            "Angola",
            "Benin",
            "Botswana",
            "Burkina Faso",
            "Burundi",
            "Cameroon",
            "Cabo Verde",
            "Central African Republic",
            "Chad",
            "Comoros",
            "Democratic Republic of the Congo",
            "Republic of the Congo",
            "Côte d'Ivoire",
            "Djibouti",
            "Egypt",
            "Equatorial Guinea",
            "Eritrea",
            "Eswatini",
            "Ethiopia",
            "Gabon",
            "Gambia",
            "Ghana",
            "Guinea",
            "Guinea-Bissau",
            "Kenya",
            "Lesotho",
            "Liberia",
            "Libya",
            "Madagascar",
            "Malawi",
            "Mali",
            "Mauritania",
            "Mauritius",
            "Morocco",
            "Mozambique",
            "Namibia",
            "Niger",
            "Nigeria",
            "Rwanda",
            "Sao Tome and Principe",
            "Senegal",
            "Seychelles",
            "Sierra Leone",
            "Somalia",
            "South Africa",
            "South Sudan",
            "Sudan",
            "United Republic of Tanzania",
            "Togo",
            "Tunisia",
            "Uganda",
            "Western Sahara",
            "Zambia",
            "Zimbabwe",
        ]),
        "Association of Southeast Asian Nations" => Some(&[
            "Brunei Darussalam",
            "Cambodia",
            "Indonesia",
            "Lao People's Democratic Republic",
            "Malaysia",
            "Myanmar",
            "Philippines",
            "Singapore",
            "Thailand",
            "Timor-Leste",
            "Viet Nam",
        ]),
        "BRICS" => Some(&[
            "Brazil",
            "China",
            "Egypt",
            "Ethiopia",
            "India",
            "Indonesia",
            "Iran (Islamic Republic of)",
            "Russian Federation",
            "Saudi Arabia",
            "South Africa",
            "United Arab Emirates",
        ]),
        "European Union" => Some(&[
            "Austria",
            "Belgium",
            "Bulgaria",
            "Croatia",
            "Cyprus",
            "Czechia",
            "Denmark",
            "Estonia",
            "Finland",
            "France",
            "Germany",
            "Greece",
            "Hungary",
            "Ireland",
            "Italy",
            "Latvia",
            "Lithuania",
            "Luxembourg",
            "Malta",
            "Netherlands",
            "Poland",
            "Portugal",
            "Romania",
            "Slovakia",
            "Slovenia",
            "Spain",
            "Sweden",
        ]),
        "G20" => Some(&[
            "African Union",
            "Argentina",
            "Australia",
            "Brazil",
            "Canada",
            "China",
            "European Union",
            "France",
            "Germany",
            "India",
            "Indonesia",
            "Italy",
            "Japan",
            "Mexico",
            "Russian Federation",
            "Saudi Arabia",
            "South Africa",
            "Republic of Korea",
            "Türkiye",
            "United Kingdom",
            "United States of America",
        ]),
        "North Atlantic Treaty Organization" => Some(&[
            "Albania",
            "Belgium",
            "Bulgaria",
            "Canada",
            "Croatia",
            "Czechia",
            "Denmark",
            "United Kingdom",
            "Estonia",
            "Finland",
            "France",
            "Germany",
            "Greece",
            "Hungary",
            "Iceland",
            "Italy",
            "Latvia",
            "Lithuania",
            "Luxembourg",
            "North Macedonia",
            "Montenegro",
            "Netherlands",
            "Norway",
            "Poland",
            "Portugal",
            "Romania",
            "Slovakia",
            "Slovenia",
            "Spain",
            "Sweden",
            "Türkiye",
            "United States of America",
        ]),
        "UN Security Council" => Some(&[
            "Bahrain",
            "China",
            "Colombia",
            "Democratic Republic of the Congo",
            "Denmark",
            "France",
            "Greece",
            "Latvia",
            "Liberia",
            "Pakistan",
            "Panama",
            "Russian Federation",
            "Somalia",
            "United Kingdom",
            "United States of America",
        ]),
        _ => None,
    }
}

fn get_member_flags(template: &str) -> Option<&'static [&'static str]> {
    match template {
        "African Union" => Some(&[
            "🇩🇿", "🇦🇴", "🇧🇯", "🇧🇼", "🇧🇫", "🇧🇮", "🇨🇲", "🇨🇻", "🇨🇫", "🇹🇩", "🇰🇲", "🇨🇩", "🇨🇬", "🇨🇮",
            "🇩🇯", "🇪🇬", "🇬🇶", "🇪🇷", "🇸🇿", "🇪🇹", "🇬🇦", "🇬🇲", "🇬🇭", "🇬🇳", "🇬🇼", "🇰🇪", "🇱🇸", "🇱🇷",
            "🇱🇾", "🇲🇬", "🇲🇼", "🇲🇱", "🇲🇷", "🇲🇺", "🇲🇦", "🇲🇿", "🇳🇦", "🇳🇪", "🇳🇬", "🇷🇼", "🇸🇹", "🇸🇳",
            "🇸🇨", "🇸🇱", "🇸🇴", "🇿🇦", "🇸🇸", "🇸🇩", "🇹🇿", "🇹🇬", "🇹🇳", "🇺🇬", "🇪🇭", "🇿🇲", "🇿🇼",
        ]),
        "Association of Southeast Asian Nations" => Some(&[
            "🇧🇳", "🇰🇭", "🇮🇩", "🇱🇦", "🇲🇾", "🇲🇲", "🇵🇭", "🇸🇬", "🇹🇭", "🇹🇱", "🇻🇳",
        ]),
        "BRICS" => Some(&[
            "🇧🇷", "🇨🇳", "🇪🇬", "🇪🇹", "🇮🇳", "🇮🇩", "🇮🇷", "🇷🇺", "🇸🇦", "🇿🇦", "🇦🇪",
        ]),
        "European Union" => Some(&[
            "🇦🇹", "🇧🇪", "🇧🇬", "🇭🇷", "🇨🇾", "🇨🇿", "🇩🇰", "🇪🇪", "🇫🇮", "🇫🇷", "🇩🇪", "🇬🇷", "🇭🇺", "🇮🇪",
            "🇮🇹", "🇱🇻", "🇱🇹", "🇱🇺", "🇲🇹", "🇳🇱", "🇵🇱", "🇵🇹", "🇷🇴", "🇸🇰", "🇸🇮", "🇪🇸", "🇸🇪",
        ]),
        "G20" => Some(&[
            "🌍", "🇦🇷", "🇦🇺", "🇧🇷", "🇨🇦", "🇨🇳", "🇪🇺", "🇫🇷", "🇩🇪", "🇮🇳", "🇮🇩", "🇮🇹", "🇯🇵", "🇲🇽",
            "🇷🇺", "🇸🇦", "🇿🇦", "🇰🇷", "🇹🇷", "🇬🇧", "🇺🇸",
        ]),
        "North Atlantic Treaty Organization" => Some(&[
            "🇦🇱", "🇧🇪", "🇧🇬", "🇨🇦", "🇭🇷", "🇨🇿", "🇩🇰", "🇬🇧", "🇪🇪", "🇫🇮", "🇫🇷", "🇩🇪", "🇬🇷", "🇭🇺",
            "🇮🇸", "🇮🇹", "🇱🇻", "🇱🇹", "🇱🇺", "🇲🇰", "🇲🇪", "🇳🇱", "🇳🇴", "🇵🇱", "🇵🇹", "🇷🇴", "🇸🇰", "🇸🇮",
            "🇪🇸", "🇸🇪", "🇹🇷", "🇺🇸",
        ]),
        "UN Security Council" => Some(&[
            "🇧🇭", "🇨🇳", "🇨🇴", "🇨🇩", "🇩🇰", "🇫🇷", "🇬🇷", "🇱🇻", "🇱🇷", "🇵🇰", "🇵🇦", "🇷🇺", "🇸🇴", "🇬🇧",
            "🇺🇸",
        ]),
        _ => None,
    }
}
