use yew::prelude::*;

#[derive(Properties, Clone, PartialEq)]
pub struct ListSearchProps {
    /// Translated.
    pub label: AttrValue,
    #[prop_or_default]
    pub placeholder: AttrValue,
    pub value: AttrValue,
    pub on_input: Callback<String>,
}

/// The search field of a [`FilteredList`](super::FilteredList).
#[function_component(ListSearch)]
pub fn list_search(props: &ListSearchProps) -> Html {
    let oninput = props.on_input.reform(|event: InputEvent| {
        event
            .target_unchecked_into::<web_sys::HtmlInputElement>()
            .value()
    });
    html! {
        <label class="filtered-list__field filtered-list__field--search">
            <span class="filtered-list__label">{props.label.clone()}</span>
            <span class="filtered-list__search">
                <i class="filtered-list__search-icon fa-solid fa-magnifying-glass" aria-hidden="true"></i>
                <input type="search" class="filtered-list__search-input" value={props.value.clone()}
                    placeholder={props.placeholder.clone()} {oninput} />
            </span>
        </label>
    }
}

#[cfg(feature = "yew-preview")]
mod preview {
    use super::*;
    use yew_preview::prelude::*;

    fn props(value: &'static str) -> ListSearchProps {
        ListSearchProps {
            label: "Search words".into(),
            placeholder: "Word".into(),
            value: value.into(),
            on_input: Callback::noop(),
        }
    }

    yew_preview::create_preview_with_tests!(
        component: ListSearch,
        default_props: props(""),
        variants: [
            ("With text", props("Apfel")),
        ],
        tests: [
            ("Shows label", has_text("Search words")),
            ("Has search field", has_attribute("type", "search")),
            ("Shows placeholder", has_attribute("placeholder", "Word")),
        ]
    );
}
