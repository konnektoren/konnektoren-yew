use yew::prelude::*;

#[function_component(InformativeResultComponent)]
pub fn informative_result_component() -> Html {
    html! {
        <div class="challenge-result">
        </div>
    }
}

#[cfg(feature = "yew-preview")]
mod preview {
    use super::*;
    use yew_preview::prelude::*;

    // An empty placeholder: informative challenges have no result to show.
    yew_preview::create_preview_with_tests!(
        component: InformativeResultComponent,
        default_props: (),
        variants: [],
        tests: [
            ("Has result wrapper", has_class("challenge-result")),
        ]
    );
}
