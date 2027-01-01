use yew::prelude::*;

#[derive(Properties, Clone, PartialEq)]
pub struct ListCountProps {
    pub matching: usize,
    pub total: usize,
    /// Translated, e.g. "Attempts".
    pub noun: AttrValue,
    /// Shows the clear button.
    #[prop_or_default]
    pub active: bool,
    /// Translated, e.g. "Clear filters".
    pub clear_label: AttrValue,
    pub on_clear: Callback<()>,
}

/// "matching / total noun", announced politely, with "Clear filters" while a search
/// or filter is set.
#[function_component(ListCount)]
pub fn list_count(props: &ListCountProps) -> Html {
    html! {
        <p class="filtered-list__count" role="status" aria-live="polite">
            {format!("{} / {} ", props.matching, props.total)}{props.noun.clone()}
            if props.active {
                <button type="button" class="filtered-list__clear" onclick={props.on_clear.reform(|_: MouseEvent| ())}>
                    <i class="filtered-list__clear-icon fa-solid fa-xmark" aria-hidden="true"></i>{props.clear_label.clone()}
                </button>
            }
        </p>
    }
}

#[cfg(feature = "yew-preview")]
mod preview {
    use super::*;
    use yew_preview::prelude::*;

    fn props(matching: usize, active: bool) -> ListCountProps {
        ListCountProps {
            matching,
            total: 8,
            noun: "Words".into(),
            active,
            clear_label: "Clear filters".into(),
            on_clear: Callback::noop(),
        }
    }

    yew_preview::create_preview_with_tests!(
        component: ListCount,
        default_props: props(8, false),
        variants: [
            ("Filtered", props(3, true)),
        ],
        tests: [
            ("Shows total", has_text("/ 8 ")),
            ("Shows noun", has_text("Words")),
            ("Is announced", has_attribute("role", "status")),
        ]
    );
}
