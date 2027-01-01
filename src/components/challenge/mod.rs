//! # Challenge Components

pub mod actions;
#[cfg(feature = "csr")]
pub mod asset_challenge;
pub mod challenge_card;
pub mod challenge_card_info;
pub mod challenge_effect;
pub mod challenge_group;
pub mod challenge_preview;
pub mod challenge_progress_badge;
pub mod challenges_summary;
pub mod contextual_choice;
pub mod contextual_choice_result;
pub mod custom;
pub mod custom_package;
pub mod custom_result;
pub mod dialog;
pub mod dialog_observer_result;
pub mod dialog_result;
pub mod embedded_challenge;
pub mod gap_fill;
pub mod gap_fill_result;
pub mod help;
pub mod informative;
pub mod informative_markdown;
pub mod informative_result;
pub mod multiple_choice;
pub mod multiple_choice_4;
pub mod multiple_choice_circle;
pub mod multiple_choice_result;
pub mod options;
pub mod ordering;
pub mod ordering_result;
pub mod placeholder;
pub mod question;
pub mod result_score;
pub mod result_summary;
pub mod sort_table;
pub mod sort_table_result;
pub mod vibrate_effect;
pub mod vocabulary;

use crate::components::{ChallengeInfoComponent, ChallengeTimerComponent};
use konnektoren_core::challenges::ChallengeVariant;
use konnektoren_core::commands::Command;
use konnektoren_core::events::Event;
use konnektoren_core::prelude::*;
use yew::prelude::*;

pub use crate::components::challenge_history::ChallengeHistorySummaryComponent;
pub use actions::{ChallengeActions, ChallengeActionsComponent};
pub use challenge_card::{ChallengeCard, ChallengeCardProps};
pub use challenge_card_info::{ChallengeCardInfo, ChallengeCardInfoProps};
pub use challenge_effect::{ChallengeEffectComponent, ChallengeEffectProps};
pub use challenge_group::{
    ChallengeGroup, ChallengeRenderContext, ChallengeRenderer, core_challenges, render_challenge,
    render_challenge_result,
};
pub use challenge_preview::{ChallengePreviewComponent, ChallengePreviewProps};
pub use challenge_progress_badge::{
    ChallengeProgressBadge, ChallengeProgressBadgeProps, best_performance, progress_hue,
};
pub use challenges_summary::{
    ChallengesSummaryComp, ChallengesSummaryConfig, ChallengesSummaryProps,
};
pub use contextual_choice::ContextualChoiceComponent;
pub use contextual_choice_result::ContextualChoiceResultComponent;
pub use custom::CustomComponent;
pub use custom_package::CustomPackageComponent;
pub use custom_result::CustomResultComponent;
pub use dialog::{DialogComponent, DialogComponentProps};
pub use dialog_observer_result::DialogObserverResultComponent;
pub use dialog_result::DialogResultComponent;
pub use embedded_challenge::{EmbeddedChallengeComponent, EmbeddedChallengeProps};
pub use gap_fill::GapFillComponent;
pub use gap_fill_result::GapFillResultComponent;
pub use help::ChallengeHelpComponent;
pub use informative::InformativeComponent;
pub use informative_markdown::InformativeMarkdownComponent;
pub use informative_result::InformativeResultComponent;
pub use multiple_choice::{MultipleChoiceComponent, MultipleChoiceComponentProps};
pub use multiple_choice_4::MultipleChoice4Component;
pub use multiple_choice_circle::MultipleChoiceCircleComponent;
pub use multiple_choice_result::MultipleChoiceResultComponent;
pub use options::OptionsComponent;
pub use ordering::OrderingComponent;
pub use ordering_result::OrderingResultComponent;
pub use placeholder::PlaceholderComponent;
pub use question::QuestionComponent;
pub use result_score::ResultScoreComponent;
pub use result_summary::ResultSummaryComponent;
pub use sort_table::SortTableComponent;
pub use sort_table_result::SortTableResultComponent;
pub use vibrate_effect::VibrateEffectComponent;
pub use vocabulary::VocabularyComponent;

#[cfg(feature = "csr")]
pub use asset_challenge::{AssetChallenge, AssetChallengeProps, ChallengeSource};

#[derive(Properties, PartialEq, Default)]
pub struct ChallengeComponentProps {
    pub challenge: Challenge,
    #[prop_or_default]
    pub variant: Option<ChallengeVariant>,
    #[prop_or_default]
    pub on_event: Option<Callback<Event>>,
    #[prop_or_default]
    pub on_command: Option<Callback<Command>>,
    #[prop_or_default]
    pub language: Option<String>,
    #[prop_or(false)]
    pub preview: bool,
}

#[function_component(ChallengeComponent)]
pub fn challenge_component(props: &ChallengeComponentProps) -> Html {
    let challenge_result = use_state(|| Option::<ChallengeResult>::None);

    let handle_event = {
        let on_event = props.on_event.clone();
        Callback::from(move |event: Event| {
            if let Some(on_event) = on_event.as_ref() {
                on_event.emit(event);
            }
        })
    };

    let handle_command = {
        let on_command = props.on_command.clone();
        Callback::from(move |command: Command| {
            if let Some(on_command) = on_command.as_ref() {
                on_command.emit(command);
            }
        })
    };

    let challenge_component = match (
        &*challenge_result,
        &props.challenge.challenge_type,
        &props.variant.clone().unwrap_or_default(),
    ) {
        (None, ChallengeType::MultipleChoice(challenge), ChallengeVariant::MultipleChoice) => {
            html! {
                <MultipleChoiceComponent challenge={challenge.clone()}
                on_event={handle_event}
               on_command={handle_command} />
            }
        }
        (
            None,
            ChallengeType::MultipleChoice(challenge),
            ChallengeVariant::MultipleChoiceCircle,
        ) => html! {
            <MultipleChoiceCircleComponent challenge={challenge.clone()}
                on_event={handle_event}
               on_command={handle_command} />
        },
        (None, ChallengeType::MultipleChoice(challenge), ChallengeVariant::MultipleChoice4) => {
            html! {
                <MultipleChoice4Component challenge={challenge.clone()}
                    on_event={handle_event}
                    on_command={handle_command} />
            }
        }
        (None, ChallengeType::ContextualChoice(challenge), ChallengeVariant::ContextualChoice) => {
            html! {
                <ContextualChoiceComponent challenge={challenge.clone()}
                on_event={handle_event}
               on_command={handle_command} />
            }
        }
        (None, ChallengeType::GapFill(challenge), _) => html! {
            <GapFillComponent challenge={challenge.clone()} on_event={handle_event}
           on_command={handle_command} />
        },
        (None, ChallengeType::SortTable(challenge), ChallengeVariant::SortTable) => html! {
            <SortTableComponent challenge={challenge.clone()} on_event={handle_event}
           on_command={handle_command} />
        },
        (None, ChallengeType::Informative(challenge), ChallengeVariant::InformativeText) => html! {
            <InformativeComponent challenge={challenge.clone()} on_command={handle_command} language={props.language.clone()} />
        },
        (None, ChallengeType::Informative(challenge), ChallengeVariant::InformativeMarkdown) => {
            html! {
                <InformativeMarkdownComponent challenge={challenge.clone()} on_command={handle_command} language={props.language.clone()}  />
            }
        }
        (None, ChallengeType::Ordering(challenge), _) => html! {
            <OrderingComponent challenge={challenge.clone()} on_event={handle_event}
           on_command={handle_command} />
        },
        (None, ChallengeType::Custom(challenge), ChallengeVariant::Custom) => html! {
            <CustomComponent challenge={challenge.clone()} on_event={handle_event}
           on_command={handle_command} />
        },
        (None, ChallengeType::Custom(challenge), ChallengeVariant::CustomPackage) => html! {
            <CustomPackageComponent challenge={challenge.clone()} on_event={handle_event}
           on_command={handle_command} />
        },
        (None, ChallengeType::Placeholder(challenge), _) => html! {
            <PlaceholderComponent challenge={challenge.clone()} on_command={handle_command} language={props.language.clone()} />
        },
        (None, ChallengeType::Vocabulary(challenge), _) => html! {
            <VocabularyComponent challenge={challenge.clone()} on_command={handle_command} />
        },
        (None, ChallengeType::Dialog(challenge), ChallengeVariant::DialogObserver) => html! {
            <DialogComponent
                challenge={challenge.clone()}
                on_event={handle_event}
                on_command={handle_command}
                quiz_mode={false}
            />
        },
        (None, ChallengeType::Dialog(challenge), ChallengeVariant::DialogQuiz) => html! {
            <DialogComponent
                challenge={challenge.clone()}
                on_event={handle_event}
                on_command={handle_command}
                quiz_mode={true}
            />
        },
        _ => html! {},
    };

    let challenge_result_component = match (&*challenge_result, &props.challenge.challenge_type) {
        (Some(result), ChallengeType::MultipleChoice(challenge)) => html! {
            <MultipleChoiceResultComponent challenge={challenge.clone()} challenge_result={result.clone()} />
        },
        (Some(result), ChallengeType::ContextualChoice(challenge)) => html! {
            <ContextualChoiceResultComponent challenge={challenge.clone()} challenge_result={result.clone()} />
        },
        (Some(result), ChallengeType::GapFill(challenge)) => html! {
            <GapFillResultComponent challenge={challenge.clone()} challenge_result={result.clone()} />
        },
        (Some(result), ChallengeType::Ordering(challenge)) => html! {
            <OrderingResultComponent challenge={challenge.clone()} challenge_result={result.clone()} />
        },
        (Some(_), ChallengeType::Dialog(challenge))
            if props.variant == Some(ChallengeVariant::DialogObserver) =>
        {
            html! {
                <DialogObserverResultComponent challenge={challenge.clone()} />
            }
        }
        (Some(result), ChallengeType::Dialog(challenge)) => html! {
            <DialogResultComponent challenge={challenge.clone()} challenge_result={result.clone()} variant={props.variant.clone()} />
        },
        _ => html! {},
    };

    let challenge_header = {
        html! {
            <div class="challenge__header">
                <ChallengeInfoComponent
                    challenge_config={props.challenge.challenge_config.clone()}
                    open={!props.preview}
                />
                <ChallengeTimerComponent challenge={props.challenge.clone()} running={true} />
            </div>
        }
    };

    html! {
        <div class="challenge">
            {challenge_header}
            {challenge_component}
            {challenge_result_component}
        </div>
    }
}

#[cfg(feature = "yew-preview")]
mod preview {
    use super::*;
    use yew_preview::prelude::*;

    yew_preview::create_preview!(
        ChallengeComponent,
        ChallengeComponentProps::default(),
        (
            "preview-mode",
            ChallengeComponentProps {
                preview: true,
                ..ChallengeComponentProps::default()
            }
        ),
    );
}
