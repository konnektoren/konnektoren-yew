use crate::components::map::SCALE;
use crate::components::{BrowserCoordinate, ModelCoordinate};
use konnektoren_core::challenges::ChallengeConfig;
use yew::prelude::*;

#[derive(Clone, PartialEq, Properties)]
pub struct SvgChallengeProps {
    pub challenge: ChallengeConfig,
    pub on_click: Callback<(ChallengeConfig, BrowserCoordinate)>,
    pub class_name: String,
    #[prop_or(5.0)]
    pub radius: f64,
}

#[function_component(SvgChallenge)]
pub fn svg_challenge(props: &SvgChallengeProps) -> Html {
    let model_pos = ModelCoordinate(
        props.challenge.position.unwrap_or_default().0,
        props.challenge.position.unwrap_or_default().1,
    );
    let svg_pos = model_pos.to_svg(SCALE);
    let name = props.challenge.name.clone();
    let radius = props.radius;
    let font_size = (radius * 0.7).max(2.0);
    let label_offset = radius + font_size * 0.3;

    let on_click = {
        let challenge = props.challenge.clone();
        let callback = props.on_click.clone();
        Callback::from(move |e: MouseEvent| {
            let challenge = challenge.clone();
            let callback = callback.clone();
            e.stop_propagation();
            let (x, y) = (e.offset_x() as f64, e.offset_y() as f64);
            let browser_coord = BrowserCoordinate(x, y);
            callback.emit((challenge, browser_coord));
        })
    };

    html! {
        <>
            <circle
                class={props.class_name.clone()}
                cx={svg_pos.0.to_string()}
                cy={svg_pos.1.to_string()}
                r={radius.to_string()}
                onclick={on_click.clone()}
            />
            <text
                x={svg_pos.0.to_string()}
                y={(svg_pos.1 as f64 + label_offset).to_string()}
                font-size={font_size.to_string()}
                text-anchor="middle"
                class="map-challenge-label"
                onclick={on_click}
            >
                {name}
            </text>
        </>
    }
}

#[cfg(feature = "yew-preview")]
mod preview {
    use super::*;
    use yew_preview::prelude::*;

    /// The node is an SVG fragment, so it needs a surrounding `<svg>`.
    fn in_svg(class_name: &str) -> Html {
        let challenge = ChallengeConfig {
            name: "Articles".to_string(),
            position: Some((5, 2)),
            ..ChallengeConfig::default()
        };
        html! {
            <svg xmlns="http://www.w3.org/2000/svg" width="300" height="150" viewBox="0 0 100 50">
                <SvgChallenge {challenge} class_name={class_name.to_string()}
                    on_click={Callback::noop()} />
            </svg>
        }
    }

    impl Preview for SvgChallenge {
        fn preview() -> ComponentItem {
            ComponentItem {
                name: "SvgChallenge".to_string(),
                render: vec![
                    (
                        "Default".to_string(),
                        in_svg("unselected-circle unlocked-circle"),
                    ),
                    (
                        "Selected".to_string(),
                        in_svg("selected-circle unlocked-circle"),
                    ),
                    (
                        "Locked".to_string(),
                        in_svg("unselected-circle locked-circle"),
                    ),
                ],
                args: None,
                test_cases: vec![
                    TestCase {
                        name: "Has node".to_string(),
                        matchers: vec![exists("<circle")],
                    },
                    TestCase {
                        name: "Shows name".to_string(),
                        matchers: vec![has_text("Articles")],
                    },
                ],
                ssr_runner: None,
            }
        }
    }
}
