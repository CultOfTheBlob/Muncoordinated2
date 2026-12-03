use leptos::ev::{KeyboardEvent, MouseEvent};
use leptos::prelude::*;

/// A basic combobox
#[component]
pub fn ComboBox(
    options: Vec<String>,
    #[prop(into)] selected: RwSignal<Option<String>>,
    #[prop(into)] label: String,
    #[prop(optional, into)] placeholder: String,
) -> impl IntoView {
    let (query, set_query) = signal(selected.get_untracked().unwrap_or_default());
    let (is_open, set_is_open) = signal(false);
    let (active_idx, set_active_idx) = signal::<usize>(0);

    let filtered = Memo::new(move |_| {
        let q = query.get().trim().to_lowercase();

        if q.is_empty() {
            options.clone()
        } else {
            options
                .iter()
                .filter(|opt| opt.to_lowercase().contains(&q))
                .cloned()
                .collect()
        }
    });

    let commit_selection = move |value: String| {
        set_query.set(value.clone());
        selected.set(Some(value));
        set_is_open.set(false);
        set_active_idx.set(0);
    };

    let on_keydown = move |ev: KeyboardEvent| {
        let items = filtered.get();
        match ev.key().as_str() {
            "ArrowDown" => {
                ev.prevent_default();
                set_is_open.set(true);

                if !items.is_empty() {
                    set_active_idx
                        .update(|i| *i = i.saturating_add(1).checked_rem(items.len()).unwrap_or(0));
                }
            }
            "ArrowUp" => {
                ev.prevent_default();
                set_is_open.set(true);

                if !items.is_empty() {
                    set_active_idx.update(|i| {
                        *i = i.checked_sub(1).unwrap_or(items.len().saturating_sub(1));
                    });
                }
            }
            "Enter" => {
                if is_open.get() {
                    ev.prevent_default();

                    if let Some(item) = items.get(active_idx.get()).cloned() {
                        commit_selection(item);
                    }
                }
            }
            "Escape" => {
                set_is_open.set(false);
            }
            _ => {}
        }
    };

    view! {
        <div class="field">
            <label>{label}</label>

            <div class="combo-box" class:is-open=move || is_open.get()>
                <div class="combo-box__control">
                    <input
                        type="text"
                        class="combo-box__input"
                        role="combobox"
                        aria-expanded=move || is_open.get().to_string()
                        aria-autocomplete="list"
                        placeholder=placeholder
                        prop:value=query

                        on:focus=move |_| set_is_open.set(true)
                        on:blur=move |_| set_is_open.set(false)
                        on:input=move |ev| {
                            let val = event_target_value(&ev);
                            if val.is_empty() {
                                selected.set(None);
                            }
                            set_query.set(val);
                            set_is_open.set(true);
                            set_active_idx.set(0);
                        }
                        on:keydown=on_keydown
                    />

                    <Show
                        when=move || selected.get().is_some()
                        fallback=move || {
                            view! {
                                <span
                                    class="combo-box__icon combo-box__icon--chevron"
                                    aria-hidden="true"
                                >
                                    <svg
                                        viewBox="0 0 16 16"
                                        fill="none"
                                        stroke="currentColor"
                                        stroke-width="2"
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                    >
                                        <path d="M4 6l4 4 4-4" />
                                    </svg>
                                </span>
                            }
                        }
                    >
                        <button
                            type="button"
                            class="combo-box__clear"
                            aria-label="Clear selection"
                            on:mousedown=move |ev: MouseEvent| {
                                ev.prevent_default();
                                selected.set(None);
                                set_query.set(String::new());
                                set_active_idx.set(0);
                                set_is_open.set(false);
                            }
                        >
                            <svg
                                viewBox="0 0 16 16"
                                fill="none"
                                stroke="currentColor"
                                stroke-width="2"
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                aria-hidden="true"
                            >
                                <path d="M4 4l8 8" />
                                <path d="M12 4l-8 8" />
                            </svg>
                        </button>
                    </Show>
                </div>

                <Show when=move || is_open.get() && !filtered.get().is_empty()>
                    <ul class="combo-box__list" role="listbox">
                        {move || {
                            filtered
                                .get()
                                .into_iter()
                                .enumerate()
                                .map(|(idx, item)| {
                                    let item_select = item.clone();
                                    let item_check = item.clone();
                                    view! {
                                        <li
                                            role="option"
                                            class="combo-box__option"
                                            class:is-active=move || active_idx.get() == idx
                                            aria-selected=move || {
                                                (selected.get().as_ref() == Some(&item_check)).to_string()
                                            }
                                            on:mousedown=move |ev: MouseEvent| {
                                                ev.prevent_default();
                                                commit_selection(item_select.clone());
                                            }
                                            on:mouseenter=move |_| set_active_idx.set(idx)
                                        >
                                            {item}
                                        </li>
                                    }
                                })
                                .collect_view()
                        }}
                    </ul>
                </Show>
            </div>
        </div>
    }
}
