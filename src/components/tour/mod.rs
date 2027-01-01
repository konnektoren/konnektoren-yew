mod tour_button;
mod tour_config;

pub use tour_button::TourButton;
pub use tour_config::TourConfig;
use yew::prelude::*;
use yew_tou_rs::prelude::{Tour as YewTour, TourConfig as YewTourConfig};

#[derive(Properties, Clone, PartialEq)]
pub struct TourProps {
    pub id: String,
    pub data: String,
}

#[function_component(Tour)]
pub fn tour(props: &TourProps) -> Html {
    let config: YewTourConfig = serde_yaml::from_str(&props.data).unwrap();
    html! {
        <div>
            <YewTour steps={config.steps} id={props.id.clone()} />
        </div>
    }
}

#[cfg(feature = "yew-preview")]
mod preview {
    use super::*;
    use yew_preview::prelude::*;

    yew_preview::create_preview_with_tests!(
        component: Tour,
        default_props: TourProps {
            id: "tour-preview".to_string(),
            data: r##"steps:
  - selector: "#component-preview-title, .yew-preview-component > h2"
    content: "The tour highlights one element per step."
  - selector: ".yew-preview-sidebar-section > h2"
    content: "Use **Next** and **Previous** to move between the steps.""##
                .to_string(),
        },
        variants: [],
        tests: [
            ("Shows tooltip", has_class("introjs-tooltip")),
            ("Shows first step", has_text("highlights one element")),
        ]
    );
}
