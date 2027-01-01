use super::{ChallengeActions, ChallengeActionsComponent};
use crate::components::ProgressBar;
use crate::i18n::use_i18n;
use konnektoren_core::challenges::{ChallengeInput, ChallengeResult, Ordering, OrderingResult};
use konnektoren_core::commands::{ChallengeCommand, Command};
use konnektoren_core::events::{ChallengeEvent, Event};
use rand::prelude::SliceRandom;
use yew::prelude::*;

// Props for the OrderingElement component
#[derive(Properties, Clone, PartialEq)]
pub(crate) struct OrderingElementProps {
    index: usize,
    element: String,
    is_selected: bool,
    is_dragging: bool,
    show_drop_indicator: bool,
    on_click: Callback<usize>,
    on_drag_start: Callback<DragEvent>,
    on_drag_over: Callback<DragEvent>,
    on_drag_leave: Callback<DragEvent>,
    on_drop: Callback<DragEvent>,
    on_touch_start: Callback<TouchEvent>,
    on_touch_move: Callback<TouchEvent>,
    on_touch_end: Callback<TouchEvent>,
}

#[function_component(OrderingElement)]
pub(crate) fn ordering_element(props: &OrderingElementProps) -> Html {
    let onclick = {
        let index = props.index;
        let on_click = props.on_click.clone();
        Callback::from(move |_| on_click.emit(index))
    };

    html! {
        <>
            if props.index > 0 {
                <div class={classes!(
                    "ordering__drop-indicator",
                    props.show_drop_indicator.then_some("ordering__drop-indicator--active")
                )} />
            }
            <div
                class={classes!(
                    "ordering__element",
                    props.is_dragging.then_some("ordering__element--dragging"),
                    props.is_selected.then_some("ordering__element--selected")
                )}
                draggable="true"
                data-index={props.index.to_string()}
                onclick={onclick}
                ondragstart={props.on_drag_start.clone()}
                ondragover={props.on_drag_over.clone()}
                ondragleave={props.on_drag_leave.clone()}
                ondrop={props.on_drop.clone()}
                ontouchstart={props.on_touch_start.clone()}
                ontouchmove={props.on_touch_move.clone()}
                ontouchend={props.on_touch_end.clone()}
            >
                {&props.element}
            </div>
        </>
    }
}

// Props for the OrderingList component
#[derive(Properties, Clone, PartialEq)]
pub(crate) struct OrderingListProps {
    elements: Vec<String>,
    selected_index: Option<usize>,
    dragged_index: Option<usize>,
    drop_target_index: Option<usize>,
    on_click: Callback<usize>,
    on_drag_start: Callback<DragEvent>,
    on_drag_over: Callback<DragEvent>,
    on_drag_leave: Callback<DragEvent>,
    on_drop: Callback<DragEvent>,
    on_touch_start: Callback<TouchEvent>,
    on_touch_move: Callback<TouchEvent>,
    on_touch_end: Callback<TouchEvent>,
}

// List of ordering elements component
#[function_component(OrderingList)]
pub(crate) fn ordering_list(props: &OrderingListProps) -> Html {
    html! {
        <div class="ordering__elements-list">
            {props.elements.iter().enumerate().map(|(index, element)| {
                let is_dragging = props.dragged_index == Some(index);
                let is_selected = props.selected_index == Some(index);
                let show_drop_indicator = props.drop_target_index == Some(index);

                html! {
                    <OrderingElement
                        key={index}
                        {index}
                        element={element.clone()}
                        {is_selected}
                        {is_dragging}
                        {show_drop_indicator}
                        on_click={props.on_click.clone()}
                        on_drag_start={props.on_drag_start.clone()}
                        on_drag_over={props.on_drag_over.clone()}
                        on_drag_leave={props.on_drag_leave.clone()}
                        on_drop={props.on_drop.clone()}
                        on_touch_start={props.on_touch_start.clone()}
                        on_touch_move={props.on_touch_move.clone()}
                        on_touch_end={props.on_touch_end.clone()}
                    />
                }
            }).collect::<Html>()}
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct OrderingComponentProps {
    pub challenge: Ordering,
    #[prop_or_default]
    pub on_event: Option<Callback<Event>>,
    #[prop_or_default]
    pub on_command: Option<Callback<Command>>,
}

#[function_component(OrderingComponent)]
pub fn ordering_component(props: &OrderingComponentProps) -> Html {
    let i18n = use_i18n();
    let current_item = use_state(|| 0);
    let dragged_index = use_state(|| None::<usize>);
    let drop_target_index = use_state(|| None::<usize>);
    let selected_index = use_state(|| None::<usize>);
    // Initialize with shuffled order
    let current_order = use_state(|| {
        if let Some(item) = props.challenge.items.first() {
            let mut indices: Vec<usize> = (0..item.elements.len()).collect();
            use rand::seq::SliceRandom;
            indices.shuffle(&mut rand::rng());
            indices
        } else {
            vec![]
        }
    });
    let challenge_result = use_state(|| ChallengeResult::Ordering(vec![]));

    // Helper function to get ordered elements
    let get_ordered_elements = {
        let current_order = current_order.clone();
        move |elements: &[String]| -> Vec<String> {
            current_order
                .iter()
                .map(|&idx| elements[idx].clone())
                .collect()
        }
    };

    let handle_click = {
        let selected_index = selected_index.clone();
        let current_order = current_order.clone();
        Callback::from(move |index: usize| {
            #[cfg(feature = "csr")]
            {
                if let Some(selected_idx) = *selected_index {
                    if selected_idx != index {
                        // Swap elements
                        let mut new_order = (*current_order).clone();
                        new_order.swap(selected_idx, index);
                        current_order.set(new_order);
                    }
                    selected_index.set(None);
                } else {
                    selected_index.set(Some(index));
                }
            }
        })
    };

    let handle_drag_start = {
        let dragged_index = dragged_index.clone();
        Callback::from(move |event: DragEvent| {
            #[cfg(feature = "csr")]
            {
                use wasm_bindgen::JsCast;
                use web_sys::Element;

                if let Some(target) = event.target_dyn_into::<Element>() {
                    if let Ok(index) = target
                        .get_attribute("data-index")
                        .unwrap_or_default()
                        .parse::<usize>()
                    {
                        if let Some(data_transfer) = event.data_transfer() {
                            let _ = data_transfer.set_data("text/plain", &index.to_string());
                        }
                        dragged_index.set(Some(index));
                    }
                }
            }
        })
    };

    let handle_drag_over = {
        let drop_target_index = drop_target_index.clone();
        Callback::from(move |event: DragEvent| {
            #[cfg(feature = "csr")]
            {
                use wasm_bindgen::JsCast;
                use web_sys::Element;

                event.prevent_default();
                if let Some(target) = event.target_dyn_into::<Element>() {
                    if let Ok(index) = target
                        .get_attribute("data-index")
                        .unwrap_or_default()
                        .parse()
                    {
                        drop_target_index.set(Some(index));
                    }
                }
            }
        })
    };

    let handle_drag_leave = {
        let drop_target_index = drop_target_index.clone();
        Callback::from(move |_: DragEvent| {
            #[cfg(feature = "csr")]
            {
                drop_target_index.set(None);
            }
        })
    };

    let handle_drop = {
        let current_order = current_order.clone();
        let dragged_index = dragged_index.clone();
        let drop_target_index = drop_target_index.clone();
        Callback::from(move |event: DragEvent| {
            #[cfg(feature = "csr")]
            {
                use wasm_bindgen::JsCast;
                use web_sys::Element;

                event.prevent_default();
                if let Some(target) = event.target_dyn_into::<Element>() {
                    if let (Some(source_idx), Ok(target_idx)) = (
                        *dragged_index,
                        target
                            .get_attribute("data-index")
                            .unwrap_or_default()
                            .parse::<usize>(),
                    ) {
                        // Swap positions in current_order
                        let mut new_order = (*current_order).clone();
                        new_order.swap(source_idx, target_idx);
                        current_order.set(new_order);
                    }
                }
                dragged_index.set(None);
                drop_target_index.set(None);
            }
        })
    };

    let handle_touch_start = {
        let dragged_index = dragged_index.clone();
        Callback::from(move |event: TouchEvent| {
            #[cfg(feature = "csr")]
            {
                use wasm_bindgen::JsCast;
                use web_sys::Element;

                event.prevent_default();
                if let Ok(target) = event.target().unwrap().dyn_into::<Element>() {
                    if let Ok(index) = target
                        .get_attribute("data-index")
                        .unwrap_or_default()
                        .parse()
                    {
                        dragged_index.set(Some(index));
                    }
                }
            }
        })
    };

    let handle_touch_move = {
        let current_order = current_order.clone();
        let dragged_index = dragged_index.clone();
        let drop_target_index = drop_target_index.clone();
        Callback::from(move |event: TouchEvent| {
            #[cfg(feature = "csr")]
            {
                use wasm_bindgen::JsCast;
                use web_sys::Element;

                event.prevent_default();
                if let Some(touch) = event.touches().get(0) {
                    let target = touch.target().unwrap();
                    if let Ok(element) = target.dyn_into::<Element>() {
                        if let Ok(target_idx) = element
                            .get_attribute("data-index")
                            .unwrap_or_default()
                            .parse()
                        {
                            drop_target_index.set(Some(target_idx));

                            // If we have both indices, perform the swap
                            if let Some(source_idx) = *dragged_index {
                                if source_idx != target_idx {
                                    let mut new_order = (*current_order).clone();
                                    new_order.swap(source_idx, target_idx);
                                    current_order.set(new_order);
                                }
                            }
                        }
                    }
                }
            }
        })
    };

    let handle_touch_end = {
        let dragged_index = dragged_index.clone();
        let drop_target_index = drop_target_index.clone();
        Callback::from(move |_: TouchEvent| {
            #[cfg(feature = "csr")]
            {
                dragged_index.set(None);
                drop_target_index.set(None);
            }
        })
    };

    let handle_action = {
        let current_item = current_item.clone();
        let current_order = current_order.clone();
        let challenge = props.challenge.clone();
        let challenge_result = challenge_result.clone();
        let on_command = props.on_command.clone();
        let on_event = props.on_event.clone();

        Callback::from(move |action: ChallengeActions| match action {
            ChallengeActions::Next => {
                let next_index = *current_item + 1;
                let current_index = *current_item; // Get the current index as usize

                // Check if current order is correct and emit event
                if let Some(item) = challenge.items.get(current_index) {
                    if let Some(on_event) = on_event.as_ref() {
                        let is_correct = item.correct_order == *current_order;
                        if is_correct {
                            on_event.emit(Event::Challenge(ChallengeEvent::SolvedCorrect(
                                current_index,
                            )));
                        } else {
                            on_event.emit(Event::Challenge(ChallengeEvent::SolvedIncorrect(
                                current_index,
                            )));
                        }
                    }
                }

                // Save current result
                let result = OrderingResult {
                    order: (*current_order).clone(),
                };

                let mut challenge_result_update = (*challenge_result).clone();
                challenge_result_update
                    .set_input(current_index, ChallengeInput::Ordering(result))
                    .unwrap();
                challenge_result.set(challenge_result_update);

                if next_index < challenge.items.len() {
                    // Initialize order for next item
                    if let Some(next_item) = challenge.items.get(next_index) {
                        let mut indices: Vec<usize> = (0..next_item.elements.len()).collect();
                        indices.shuffle(&mut rand::rng());
                        current_order.set(indices);
                    }

                    // Move to next item
                    current_item.set(next_index);

                    if let Some(on_command) = on_command.as_ref() {
                        on_command.emit(Command::Challenge(ChallengeCommand::NextTask));
                    }
                } else if let Some(on_command) = on_command.as_ref() {
                    on_command.emit(Command::Challenge(ChallengeCommand::Finish(Some(
                        (*challenge_result).clone(),
                    ))));
                }
            }
            ChallengeActions::Previous => {
                if *current_item > 0 {
                    let prev_index = *current_item - 1;

                    // Initialize order for previous item
                    if let Some(prev_item) = challenge.items.get(prev_index) {
                        let mut indices: Vec<usize> = (0..prev_item.elements.len()).collect();
                        indices.shuffle(&mut rand::rng());
                        current_order.set(indices);
                    }

                    current_item.set(prev_index);

                    if let Some(on_command) = on_command.as_ref() {
                        on_command.emit(Command::Challenge(ChallengeCommand::PreviousTask));
                    }
                }
            }
            ChallengeActions::Help => {}
        })
    };

    let current_ordering_item = props.challenge.items.get(*current_item);
    if let Some(item) = current_ordering_item {
        let ordered_elements = get_ordered_elements(&item.elements);

        html! {
            <div class="ordering">
                <h2 class="ordering__title">{&props.challenge.name}</h2>
                <ProgressBar
                    value={*current_item}
                    max={props.challenge.items.len()}
                    label={format!("{} {} {} {}", i18n.t("Item"), (*current_item) + 1, i18n.t("of"), props.challenge.items.len())}
                />
                <div class="ordering__elements">
                    <OrderingList
                        elements={ordered_elements}
                        selected_index={*selected_index}
                        dragged_index={*dragged_index}
                        drop_target_index={*drop_target_index}
                        on_click={handle_click}
                        on_drag_start={handle_drag_start}
                        on_drag_over={handle_drag_over}
                        on_drag_leave={handle_drag_leave}
                        on_drop={handle_drop}
                        on_touch_start={handle_touch_start}
                        on_touch_move={handle_touch_move}
                        on_touch_end={handle_touch_end}
                    />
                </div>
                <ChallengeActionsComponent on_action={handle_action} />
            </div>
        }
    } else {
        html! {}
    }
}

#[cfg(feature = "yew-preview")]
mod preview {
    use super::*;
    use konnektoren_core::challenges::OrderingItem;
    use yew_preview::prelude::*;

    fn create_test_challenge() -> Ordering {
        Ordering {
            id: "test-ordering".to_string(),
            name: "Test Ordering Challenge".to_string(),
            description: "Order the elements correctly".to_string(),
            items: vec![
                OrderingItem {
                    elements: vec![
                        "First".to_string(),
                        "Second".to_string(),
                        "Third".to_string(),
                        "Fourth".to_string(),
                    ],
                    correct_order: vec![0, 1, 2, 3],
                },
                OrderingItem {
                    elements: vec![
                        "Apple".to_string(),
                        "Banana".to_string(),
                        "Cherry".to_string(),
                        "Date".to_string(),
                    ],
                    correct_order: vec![0, 1, 2, 3],
                },
            ],
        }
    }

    yew_preview::create_preview!(
        OrderingComponent,
        OrderingComponentProps {
            challenge: create_test_challenge(),
            on_command: None,
            on_event: None,
        },
    );

    fn element(is_selected: bool, is_dragging: bool, drop_target: bool) -> OrderingElementProps {
        OrderingElementProps {
            index: 1,
            element: "Second".to_string(),
            is_selected,
            is_dragging,
            show_drop_indicator: drop_target,
            on_click: Callback::noop(),
            on_drag_start: Callback::noop(),
            on_drag_over: Callback::noop(),
            on_drag_leave: Callback::noop(),
            on_drop: Callback::noop(),
            on_touch_start: Callback::noop(),
            on_touch_move: Callback::noop(),
            on_touch_end: Callback::noop(),
        }
    }

    yew_preview::create_preview_with_tests!(
        component: OrderingElement,
        default_props: element(false, false, false),
        variants: [
            ("Selected", element(true, false, false)),
            ("Dragging", element(false, true, false)),
            ("Drop target", element(false, false, true)),
        ],
        tests: [
            ("Shows text", has_text("Second")),
            ("Is draggable", has_attribute("draggable", "true")),
        ]
    );

    fn list(selected_index: Option<usize>) -> OrderingListProps {
        OrderingListProps {
            elements: create_test_challenge().items[0].elements.clone(),
            selected_index,
            dragged_index: None,
            drop_target_index: None,
            on_click: Callback::noop(),
            on_drag_start: Callback::noop(),
            on_drag_over: Callback::noop(),
            on_drag_leave: Callback::noop(),
            on_drop: Callback::noop(),
            on_touch_start: Callback::noop(),
            on_touch_move: Callback::noop(),
            on_touch_end: Callback::noop(),
        }
    }

    yew_preview::create_preview_with_tests!(
        component: OrderingList,
        default_props: list(None),
        variants: [
            ("Selected", list(Some(1))),
        ],
        tests: [
            ("Has list wrapper", has_class("ordering__elements-list")),
            ("Shows all elements", has_text("First"), has_text("Fourth")),
        ]
    );
}
