use konnektoren_yew_core::Icon;
use yew::prelude::*;

#[derive(Properties, Clone, PartialEq)]
pub struct SeasonalEventCardProps {
    pub title: AttrValue,
    pub message: AttrValue,
    pub action_label: AttrValue,
    pub action_url: AttrValue,
    #[prop_or_default]
    pub icon: Option<String>,
}

#[function_component(SeasonalEventCard)]
pub fn seasonal_event_card(props: &SeasonalEventCardProps) -> Html {
    html! {
        <section class="seasonal-event" aria-label={props.title.clone()}>
            if let Some(icon) = &props.icon {
                <Icon icon={icon.clone()} alt={String::new()} class="seasonal-event__icon" />
            }
            <div class="seasonal-event__content">
                <h2 class="seasonal-event__title">{&props.title}</h2>
                <p>{&props.message}</p>
            </div>
            <a class="seasonal-event__action" href={props.action_url.clone()}>{&props.action_label}</a>
        </section>
    }
}

#[cfg(feature = "yew-preview")]
mod preview {
    use super::*;
    use yew_preview::prelude::*;

    fn props(icon: Option<&str>) -> SeasonalEventCardProps {
        SeasonalEventCardProps {
            title: "Advent season is here!".into(),
            message: "Discover a little surprise behind each door this December.".into(),
            action_label: "Explore the Advent calendar".into(),
            action_url: "/advent-calendar".into(),
            icon: icon.map(str::to_owned),
        }
    }

    yew_preview::create_preview_with_tests!(
        component: SeasonalEventCard,
        default_props: props(Some("fa-solid fa-gift")),
        variants: [
            ("Without icon", props(None)),
        ],
        tests: [
            ("Has card wrapper", has_class("seasonal-event")),
            ("Shows title", has_text("Advent season is here!")),
            ("Links to the event", has_attribute("href", "/advent-calendar")),
        ]
    );
}
