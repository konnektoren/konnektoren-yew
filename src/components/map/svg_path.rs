use super::SCALE;
use crate::components::ModelCoordinate;
use yew::prelude::*;

#[derive(Clone, PartialEq, Properties)]
pub struct SvgPathProps {
    pub(crate) poly: Vec<ModelCoordinate>,
    #[prop_or(1.5)]
    pub stroke_width: f64,
}

#[function_component(SvgPath)]
pub fn svg_path(props: &SvgPathProps) -> Html {
    if props.poly.is_empty() {
        return html! { <path /> };
    }
    let start_point = props.poly[0].to_svg(SCALE);
    let mut d = format!("M{} {}", start_point.0, start_point.1);

    for point in &props.poly[1..] {
        let svg_point = point.to_svg(SCALE);
        d.push_str(&format!(" L{} {}", svg_point.0, svg_point.1));
    }

    html! {
        <path
            d={d}
            class="map-path"
            fill="none"
            stroke-width={props.stroke_width.to_string()}
        />
    }
}

#[cfg(feature = "yew-preview")]
mod preview {
    use super::*;
    use yew_preview::prelude::*;

    /// The path is an SVG fragment, so it needs a surrounding `<svg>`.
    fn in_svg(poly: Vec<ModelCoordinate>, stroke_width: f64) -> Html {
        html! {
            <svg xmlns="http://www.w3.org/2000/svg" width="300" height="150" viewBox="0 0 100 50">
                <SvgPath {poly} {stroke_width} />
            </svg>
        }
    }

    impl Preview for SvgPath {
        fn preview() -> ComponentItem {
            let line = vec![ModelCoordinate(1, 1), ModelCoordinate(9, 4)];
            let bend = vec![
                ModelCoordinate(1, 4),
                ModelCoordinate(5, 1),
                ModelCoordinate(9, 4),
            ];
            ComponentItem {
                name: "SvgPath".to_string(),
                render: vec![
                    ("Default".to_string(), in_svg(line, 1.5)),
                    ("Several points".to_string(), in_svg(bend, 3.0)),
                ],
                args: None,
                test_cases: vec![
                    TestCase {
                        name: "Has path".to_string(),
                        matchers: vec![has_class("map-path")],
                    },
                    TestCase {
                        name: "Starts at the first point".to_string(),
                        matchers: vec![exists("d=\"M10 ")],
                    },
                ],
                ssr_runner: None,
            }
        }
    }
}
