use crate::themes::Themes;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;

#[component]
pub fn ThemePicker(theme: RwSignal<Themes>) -> impl IntoView {
    let (open, set_open) = signal(false);
    let picker_ref = NodeRef::<html::Div>::new();

    let _ = window_event_listener(ev::click, move |event| {
        if !open.get_untracked() {
            return;
        }

        let Some(container) = picker_ref.get_untracked() else {
            return;
        };

        let clicked_inside = event
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
            .is_some_and(|target| container.contains(Some(&target)));

        if !clicked_inside {
            set_open.set(false);
        }
    });

    let render_menu = move || {
        let select_theme = move |item: Themes| {
            theme.set(item);
            set_open.set(false);
        };

        open.get().then(move || {
            let items = Themes::ALL
                .iter()
                .copied()
                .map(|item| view! { <ThemeOption item=item theme=theme on_select=select_theme /> })
                .collect_view();

            view! {
                <ul role="listbox" class="theme-picker__menu">
                    {items}
                </ul>
            }
        })
    };

    view! {
        <div node_ref=picker_ref class="theme-picker">
            <button
                type="button"
                aria-haspopup="listbox"
                aria-expanded=move || open.get().to_string()
                aria-label="Choose theme"
                title="Choose theme"
                class="theme-picker__btn theme-picker__trigger"
                on:click=move |_| set_open.update(|v| *v = !*v)
            >
                <svg
                    xmlns="http://www.w3.org/2000/svg"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    class="theme-picker__icon"
                    width="18"
                    height="18"
                    aria-hidden="true"
                >
                    <circle cx="13.5" cy="6.5" r="1" fill="currentColor" stroke="none" />
                    <circle cx="17.5" cy="10.5" r="1" fill="currentColor" stroke="none" />
                    <circle cx="8.5" cy="7.5" r="1" fill="currentColor" stroke="none" />
                    <circle cx="6.5" cy="12.5" r="1" fill="currentColor" stroke="none" />
                    <path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.926 0 1.648-.746 1.648-1.688 0-.437-.18-.835-.437-1.125-.29-.289-.438-.652-.438-1.125a1.64 1.64 0 0 1 1.668-1.668h1.996c3.051 0 5.555-2.503 5.555-5.554C21.965 6.012 17.461 2 12 2z" />
                </svg>
            </button>

            {render_menu}
        </div>
    }
}

#[component]
fn ThemeOption(
    item: Themes,
    theme: RwSignal<Themes>,
    on_select: impl Fn(Themes) + 'static + Copy,
) -> impl IntoView {
    let is_selected = Memo::new(move |_| theme.get() == item);

    let option_class = move || {
        if is_selected.get() {
            "theme-picker__btn theme-picker__option theme-picker__option--selected"
        } else {
            "theme-picker__btn theme-picker__option"
        }
    };

    view! {
        <li class="theme-picker__item">
            <button
                type="button"
                role="option"
                aria-selected=move || is_selected.get().to_string()
                class=option_class
                on:click=move |_| on_select(item)
            >
                <span>{item.to_string()}</span>
                {move || is_selected.get().then(CheckIcon)}
            </button>
        </li>
    }
}

#[component]
fn CheckIcon() -> impl IntoView {
    view! {
        <span aria-hidden="true" class="theme-picker__check">
            <svg
                xmlns="http://www.w3.org/2000/svg"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2.5"
                stroke-linecap="round"
                stroke-linejoin="round"
                width="14"
                height="14"
            >
                <path d="M20 6 9 17l-5-5" />
            </svg>
        </span>
    }
}
