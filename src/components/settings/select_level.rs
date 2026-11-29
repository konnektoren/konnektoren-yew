use crate::components::Icon;
use crate::i18n::use_i18n;
use konnektoren_core::prelude::GamePath;
use yew::prelude::*;

#[derive(Properties, PartialEq, Default)]
pub struct SelectLevelCompProps {
    pub current: usize,
    pub levels: Vec<GamePath>,
    pub on_select: Callback<usize>,
}

const SELECT_ID: &str = "level-select";
const DESCRIPTION_ID: &str = "level-select-description";

#[function_component(SelectLevelComp)]
pub fn select_level(props: &SelectLevelCompProps) -> Html {
    let i18n = use_i18n();
    let selected = props.levels.get(props.current);
    let description = selected.and_then(|level| level.description.as_ref());
    let on_change = {
        let on_select = props.on_select.clone();
        Callback::from(move |e: Event| {
            #[cfg(feature = "csr")]
            {
                use web_sys::HtmlSelectElement;
                if let Some(select) = e.target_dyn_into::<HtmlSelectElement>()
                    && let Ok(value) = select.value().parse::<usize>()
                {
                    on_select.emit(value);
                }
            }
            #[cfg(not(feature = "csr"))]
            let _ = (e, &on_select);
        })
    };

    html! {
        <div class="select-level select-level--native">
            <label for={SELECT_ID}>{ i18n.t("Select Level") }</label>
            <div class="select-level__control">
                { selected.and_then(|level| level.icon.clone()).map(|icon| html! {
                    <Icon {icon} alt="" class="select-level__icon select-level__icon--fa"
                        image_class={Some("select-level__icon".to_owned())}
                        fallback_as_image={true} />
                }).unwrap_or_default() }
                <select id={SELECT_ID} class="select-level__select" onchange={on_change}
                    value={props.current.to_string()} disabled={props.levels.is_empty()}
                    aria-describedby={description.map(|_| DESCRIPTION_ID)}>
                    <option value="" disabled={true} selected={props.levels.is_empty()}>
                        { i18n.t("Select Level") }
                    </option>
                    { for props.levels.iter().enumerate().map(|(index, level)| html! {
                        <option value={index.to_string()} selected={index == props.current}>
                            { i18n.t(&level.name) }
                        </option>
                    }) }
                </select>
            </div>
            { description.map(|text| html! {
                <p id={DESCRIPTION_ID} class="select-level__description">{ i18n.t(text) }</p>
            }).unwrap_or_default() }
        </div>
    }
}

#[cfg(feature = "yew-preview")]
mod preview {
    use super::*;
    use yew_preview::prelude::*;

    fn level(id: &str, name: &str, description: Option<&str>, icon: Option<&str>) -> GamePath {
        GamePath {
            id: id.into(),
            name: name.into(),
            description: description.map(Into::into),
            icon: icon.map(Into::into),
            ..GamePath::default()
        }
    }

    fn rich_levels() -> Vec<GamePath> {
        vec![
            level(
                "a1",
                "Level A1",
                Some("First steps: everyday connectors such as und, aber and oder."),
                Some("/assets/challenges/images/level-a1.svg"),
            ),
            level(
                "a2",
                "Level A2",
                Some("Building sentences: join clauses with weil, dass and wenn."),
                Some("/assets/challenges/images/level-a2.svg"),
            ),
            level(
                "b1",
                "Level B1",
                Some("Telling stories: order events with nachdem, bevor and während."),
                Some("/assets/challenges/images/level-b1.svg"),
            ),
            level(
                "preview",
                "Preview",
                Some("Sample challenges: embedded and fetched datasets."),
                Some("/assets/challenges/images/level-preview.svg"),
            ),
        ]
    }

    #[function_component(InteractiveSelectLevel)]
    fn interactive_select_level(props: &SelectLevelCompProps) -> Html {
        let current = use_state(|| props.current);
        let on_select = {
            let current = current.clone();
            Callback::from(move |index| current.set(index))
        };
        html! { <SelectLevelComp current={*current} levels={props.levels.clone()} {on_select} /> }
    }

    impl Preview for SelectLevelComp {
        fn preview() -> ComponentItem {
            let mut item = InteractiveSelectLevel::preview();
            item.name = "SelectLevelComp".to_owned();
            item
        }
    }

    yew_preview::create_preview!(
        InteractiveSelectLevel,
        SelectLevelCompProps::default(),
        (
            "Game Path",
            SelectLevelCompProps {
                current: 0,
                levels: vec![GamePath::default(), GamePath::default()],
                on_select: Callback::noop(),
            }
        ),
        (
            "Icons and Descriptions",
            SelectLevelCompProps {
                current: 1,
                levels: rich_levels(),
                on_select: Callback::noop(),
            }
        ),
        (
            "Icons Without Descriptions",
            SelectLevelCompProps {
                current: 0,
                levels: rich_levels()
                    .into_iter()
                    .map(|level| GamePath {
                        description: None,
                        ..level
                    })
                    .collect(),
                on_select: Callback::noop(),
            }
        ),
        (
            "Mixed",
            SelectLevelCompProps {
                current: 2,
                levels: vec![
                    level(
                        "a1",
                        "Level A1",
                        None,
                        Some("/assets/challenges/images/level-a1.svg"),
                    ),
                    level(
                        "a2",
                        "Level A2",
                        Some("Building sentences: join clauses with weil, dass and wenn."),
                        None,
                    ),
                    level("b1", "Level B1", None, None),
                    level(
                        "c1",
                        "Level C1",
                        Some("Font Awesome icon: academic writing and complex syntax."),
                        Some("fa-solid fa-graduation-cap"),
                    ),
                ],
                on_select: Callback::noop(),
            }
        ),
    );
}
