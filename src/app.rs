use crate::components::{challenge::ChallengeComponent, game_path::GamePathComponent};
use crate::prelude::create_i18n_config;

#[cfg(feature = "chat")]
use crate::components::chat::ChatComponent;

#[cfg(feature = "yew-preview")]
use crate::components::navigation::preview::{ExampleFavourites, ExampleMenu, ExampleNavigation};

#[cfg(feature = "yew-preview")]
use crate::prelude::*;

#[cfg(feature = "yew-preview")]
use yew_router::BrowserRouter;

#[cfg(feature = "storage")]
use crate::components::profile::{ProfileConfigComponent, ProfilePointsComponent};

use crate::model::DefaultSessionInitializer;
use crate::prelude::{BrowserCoordinate, ChallengeIndex, MapComponent, ProfilePointsManager};
use crate::providers::{I18nProvider, create_repositories};
use crate::repository::LocalStorage;
use konnektoren_core::prelude::*;
use std::sync::Arc;
use yew::prelude::*;
#[cfg(feature = "yew-preview")]
use yew_preview::{create_component_group, create_component_item, prelude::*};

#[function_component]
pub fn Example() -> Html {
    let game = Game::default();
    let challenge: UseStateHandle<Option<Challenge>> = use_state(|| None);

    let new_challenge_cb = {
        let game = game.clone();
        let challenge = challenge.clone();
        Callback::from(move |challenge_config: ChallengeConfig| {
            tracing::trace!("Challenge requested: {}", challenge_config.id);
            match game.create_challenge(&challenge_config.id) {
                Ok(c) => {
                    tracing::debug!("Challenge created: {}", challenge_config.id);
                    challenge.set(Some(c))
                }
                Err(err) => tracing::error!("Error creating challenge: {:?}", err),
            }
        })
    };

    let on_map_challenge_cb = {
        let game = game.clone();
        let challenge = challenge.clone();
        Callback::from(
            move |(challenge_index, coords): (Option<ChallengeIndex>, BrowserCoordinate)| {
                let x = coords.0;
                let y = coords.1;
                if let Some(challenge_index) = challenge_index {
                    tracing::info!("Challenge index: {}, x: {}, y: {}", challenge_index, x, y);
                    if let Some(challenge_config) =
                        game.game_paths[0].challenges.get(challenge_index)
                    {
                        match game.create_challenge(&challenge_config.id) {
                            Ok(c) => {
                                tracing::debug!(
                                    "Challenge created from map: {}",
                                    challenge_config.id
                                );
                                challenge.set(Some(c))
                            }
                            Err(_) => tracing::error!("Challenge creation failed"),
                        }
                    }
                } else {
                    tracing::error!("Challenge not found");
                }
            },
        )
    };

    let profile_config_component = {
        #[cfg(feature = "storage")]
        html! {<ProfileConfigComponent />}
        #[cfg(not(feature = "storage"))]
        html! {<></>}
    };

    let profile_points_component = {
        #[cfg(feature = "storage")]
        html! {<ProfilePointsManager><ProfilePointsComponent profile={PlayerProfile::default()} /></ProfilePointsManager>}
        #[cfg(not(feature = "storage"))]
        html! {<></>}
    };
    html! {
        <div>
            {profile_config_component}
            {profile_points_component}
            <GamePathComponent game_path={game.game_paths[0].clone()} on_challenge_config={new_challenge_cb} />
            {
                if let Some(ref challenge) = *challenge {
                    html! { <ChallengeComponent challenge={challenge.clone()} /> }
                } else {
                    html! {}
                }
            }
            <MapComponent
                game_path={game.game_paths[0].clone()}
                current_challenge={0}
                on_select_challenge={on_map_challenge_cb}
            />
        </div>
    }
}

#[cfg(feature = "yew-preview")]
pub fn preview_groups() -> ComponentList {
    #[cfg(feature = "csr")]
    let loaded_multiple_choice = {
        let mut preview = AssetChallenge::preview();
        preview.name = "Multiple Choice (Embedded + HTTP)".to_owned();
        preview
    };
    #[cfg(feature = "marketplace")]
    let wallet_token_selector = {
        let mut preview =
            crate::components::marketplace::wallet::token_selector::TokenSelector::preview();
        preview.name = "TokenSelector (Wallet)".to_owned();
        preview
    };

    vec![
        create_component_group!(
            "Seasonal Events",
            konnektoren_yew_seasonal_event::BlackFriday::preview(),
            konnektoren_yew_seasonal_event::Advent::preview(),
            konnektoren_yew_seasonal_event::SeasonalEventCard::preview(),
        ),
        create_component_group!("Playback", konnektoren_yew_playback::PlaybackEnginePreview::preview(), konnektoren_yew_playback::PlaybackStatus::preview(), konnektoren_yew_playback::PlaybackNotification::preview(), konnektoren_yew_playback::PlaybackHighlight::preview(), konnektoren_yew_playback::PlaybackHighlightDemo::preview(), konnektoren_yew_playback::PlaybackElementHighlight::preview(), konnektoren_yew_playback::PlaybackCursor::preview(), konnektoren_yew_playback::PlaybackClickWave::preview(), konnektoren_yew_playback::PlaybackClickWavePreview::preview(), konnektoren_yew_playback::PlaybackOverlay::preview(), konnektoren_yew_playback::PlaybackExit::preview(), konnektoren_yew_playback::PlaybackProgress::preview()),
        create_component_group!(
            "Challenge",
            #[cfg(feature = "csr")]
            loaded_multiple_choice,
            #[cfg(feature = "effects")]
            crate::effects::blink_animation::preview::BlinkAnimationDemo::preview(),
            MultipleChoiceComponent::preview(),
            MultipleChoice4Component::preview(),
            MultipleChoiceCircleComponent::preview(),
            MultipleChoiceResultComponent::preview(),
            SortTableComponent::preview(),
            SortTableResultComponent::preview(),
            ContextualChoiceComponent::preview(),
            ContextualChoiceResultComponent::preview(),
            GapFillComponent::preview(),
            GapFillResultComponent::preview(),
            OrderingComponent::preview(),
            OrderingResultComponent::preview(),
            PlaceholderComponent::preview(),
            ChallengeComponent::preview(),
            ChallengeActionsComponent::preview(),
            ChallengeConfigComponent::preview(),
            ChallengeInfoComponent::preview(),
            ChallengeTimerComponent::preview(),
            ChallengeProgressBadge::preview(),
            ChallengeCard::preview(),
            ChallengeEffectComponent::preview(),
            ChallengePreviewComponent::preview(),
            ChallengesSummaryComp::preview(),
            ResultSummaryComponent::preview(),
            VocabularyComponent::preview(),
            DialogComponent::preview(),
            DialogResultComponent::preview(),
            DialogObserverResultComponent::preview(),
            ChallengePresenceComponent::preview(),
            ChallengeCardInfo::preview(),
            CustomComponent::preview(),
            CustomPackageComponent::preview(),
            CustomResultComponent::preview(),
            EmbeddedChallengeComponent::<crate::components::challenge::embedded_challenge::PreviewFamily>::preview(),
            InformativeResultComponent::preview(),
            VibrateEffectComponent::preview(),
        ),
        create_component_group!(
            "Challenge Parts",
            crate::components::challenge::dialog::DialogSpeakerBadge::preview(),
            crate::components::challenge::dialog::DialogBubble::preview(),
            crate::components::challenge::dialog::DialogOptions::preview(),
            crate::components::challenge::ordering::OrderingElement::preview(),
            crate::components::challenge::ordering::OrderingList::preview(),
            crate::components::challenge::vocabulary::VocabularyCard::preview(),
            crate::components::challenge::vocabulary::VocabularyPage::preview(),
            crate::components::challenge::contextual_choice::ContextualChoiceProgress::preview(),
            crate::components::challenge::contextual_choice::ContextualChoiceHelp::preview(),
            crate::components::challenge::contextual_choice::ContextualChoiceTemplate::preview(),
            crate::components::challenge::contextual_choice::ContextualChoiceSelect::preview(),
            crate::components::challenge::challenges_summary::ChallengeInfoBlock::preview(),
            crate::components::challenge::challenges_summary::LevelSection::preview(),
        ),
        #[cfg(feature = "review")]
        create_component_group!(
            "Reviews",
            ChallengeReviewComponent::preview(),
            ChallengeRatingComponent::preview(),
            konnektoren_yew_review::ReviewForm::preview(),
            konnektoren_yew_review::AverageRating::preview(),
            konnektoren_yew_review::ReviewList::preview(),
            RatingStarsComponent::preview(),
            FeedbackPopup::preview(),
        ),
        #[cfg(feature = "faq")]
        create_component_group!(
            "FAQ",
            konnektoren_yew_faq::FaqList::preview(),
            konnektoren_yew_faq::FaqLoader::preview(),
            konnektoren_yew_faq::FaqSearchPanel::preview(),
            konnektoren_yew_faq::FaqItem::preview(),
            konnektoren_yew_faq::FaqTag::preview(),
        ),
        create_component_group!(
            "Challenge Completion",
            ChallengeCompletion::preview(),
            ChallengeResultDetails::preview(),
        ),
        #[cfg(feature = "history")]
        create_component_group!(
            "History",
            konnektoren_yew_history::HistoryView::<konnektoren_yew_history::sample::SampleHistory>::preview(),
            konnektoren_yew_history::HistoryPreview::<konnektoren_yew_history::sample::SampleHistory>::preview(),
            konnektoren_yew_history::HistoryView::<konnektoren_yew_history::sample::challenge::SampleAttempts>::preview(),
            konnektoren_yew_history::HistoryPreview::<konnektoren_yew_history::sample::challenge::SampleAttempts>::preview(),
            konnektoren_yew_history::HistoryEntryRow::preview(),
        ),
        create_component_group!(
            "Challenge History",
            ChallengeHistorySummaryComponent::preview(),
            ChallengeHistoryTable::preview(),
            ChallengeHistoryList::preview(),
            ChallengeAttemptHistory::preview(),
        ),
        create_component_group!(
            "Analytics",
            SuccessRateComponent::preview(),
            AverageTimeTakenComponent::preview(),
            ActivityHeatmapComponent::preview(),
            crate::components::analytics::activity_heatmap::DayDetailModal::preview(),
            crate::components::analytics::success_rate::SuccessRateThresholds::preview(),
        ),
        create_component_group!(
            "Profile",
            ProfileConfigComponent::preview(),
            ProfilePointsComponent::preview()
        ),
        create_component_group!(
            "Game",
            #[cfg(feature = "csr")]
            GameLoaderPreview::preview(),
            MapComponent::preview(),
            crate::components::SvgMap::preview(),
            crate::components::SvgChallenge::preview(),
            crate::components::SvgPath::preview(),
            GamePathComponent::preview(),
            ProgressBar::preview(),
            QuestionComponent::preview(),
            LeaderboardComp::preview()
        ),
        create_component_group!(
            "UI Components",
            InformativeComponent::preview(),
            InformativeMarkdownComponent::preview(),
            #[cfg(feature = "effects")]
            ReadText::preview(),
            TranslateComponent::preview(),
            SwipeComponent::preview(),
            VideoComponent::preview(),
            TimerComponent::preview(),
        ),
        #[cfg(feature = "slideshow")]
        create_component_group!("Slideshow", Slideshow::preview(), Slide::preview()),
        create_component_group!(
            "Settings",
            DomainSelectorComponent::preview(),
            OptionsComponent::preview(),
            SelectLanguage::preview(),
            SelectLevelComp::preview(),
            SettingsComponent::preview(),
            MusicComponent::preview(),
            MusicConfig::preview(),
            SoundConfig::preview(),
            SelectDesign::preview(),
            SelectTheme::preview(),
            AppVersionComponent::preview(),
            AppDependenciesComponent::preview(),
            #[cfg(feature = "gdrive")]
            GDriveBackupComponent::preview(),
        ),
        create_component_group!(
            "Achievements",
            AchievementComponent::preview(),
            AchievementRequirements::preview(),
            AchievementUnlockedComponent::preview(),
            #[cfg(feature = "certificates")]
            AchievementsComponent::preview(),
            #[cfg(feature = "certificates")]
            crate::components::CertificateSummary::preview(),
        ),
        crate::components::license_credits::preview::group(),
        #[cfg(feature = "certificates")]
        create_component_group!(
            "Certificates",
            CertificateComponent::preview(),
            CertificateImageComponent::preview()
        ),
        create_component_group!("Navigation", ExampleNavigation::preview(), ExampleMenu::preview(), ExampleFavourites::preview()),
        #[cfg(feature = "marketplace")]
        create_component_group!(
            "Marketplace",
            ProductComponent::preview(),
            ProductCatalogComponent::preview(),
            ShoppingCartComponent::preview(),
            CartBadgeComponent::preview(),
            crate::components::marketplace::token::TokenDisplay::preview(),
            crate::components::marketplace::token::TokenSelector::preview(),
            wallet_token_selector,
            #[cfg(feature = "csr")]
            WalletComponent::<crate::components::marketplace::wallet::ton::TonWalletProvider>::preview(),
            #[cfg(feature = "solana")]
            WalletComponent::<crate::components::marketplace::wallet::solana::SolanaWalletProvider>::preview(),
        ),
        create_component_group!(
            "Ads",
            GumroadSubscribeComponent::preview(),
            GumroadProductAdComponent::preview(),
            BuyMeCoffeeComponent::preview(),
            BlogAdComponent::preview(),
            AdvertisementComponent::preview(),
        ),
        create_component_group!(
            "Misc",
            SharePageComp::preview(),
            create_component_item!("Example", Example, vec![("default", ())]),
            Badge::preview(),
            SocialLinks::preview(),
            Logo::preview(),
            InboxComponent::preview(),
            SeoComponent::preview(),
            #[cfg(feature = "chat")]
            ChatComponent::preview(),
        ),
        #[cfg(feature = "tour")]
        create_component_group!(
            "Tour",
            crate::prelude::TourConfig::preview(),
            TourButton::preview(),
            // The tour reads the window size while rendering.
            #[cfg(feature = "csr")]
            crate::components::tour::Tour::preview(),
        ),
        create_component_group!(
            "Basics",
            LoadingState::preview(),
            ErrorState::preview(),
            EmptyState::preview(),
            StatusMessage::preview(),
            Pill::preview(),
            StatGrid::preview(),
            FilteredList::preview(),
            konnektoren_yew_core::ListSearch::preview(),
            konnektoren_yew_core::ListFilterField::preview(),
            konnektoren_yew_core::ListSortField::preview(),
            konnektoren_yew_core::ListCount::preview(),
            konnektoren_yew_core::ListRows::preview(),
            Time::preview(),
            Icon::preview(),
        ),
    ]
}

#[function_component]
pub fn App() -> Html {
    tracing::trace!("App render");

    #[cfg(feature = "yew-preview")]
    let groups: ComponentList = preview_groups();

    #[cfg(feature = "yew-preview")]
    tracing::debug!("Preview component groups loaded: {}", groups.len());

    let i18n_config = create_i18n_config();

    tracing::debug!(
        "Initialized I18nConfig with default language: {}",
        i18n_config.default_language.native_name()
    );

    let storage = LocalStorage::new(None);
    let session_initilizer = DefaultSessionInitializer;
    let repository_config = create_repositories(storage, Arc::new(session_initilizer));
    tracing::debug!("Repositories initialized (LocalStorage backend)");

    #[cfg(feature = "yew-preview")]
    html! {
        <BrowserRouter>
        <RepositoryProvider config={repository_config}>
        <ThemeProvider>
        <DesignProvider>
        <I18nProvider config={i18n_config}>
            <GameControllerProvider>
            <div style="
                font-family: Arial, sans-serif;
                height: 100vh;
                display: flex;
                flex-direction: column;
                overflow: hidden;
            ">
                <div style="
                    padding: 10px;
                    background-color: #f8f8f8;
                    border-bottom: 1px solid #ccc;
                    flex-shrink: 0;
                    display: flex;
                    align-items: center;
                    justify-content: center;
                    position: relative;
                ">
                    <h1 id="component-preview-title" style="text-align: center; margin: 0;">
                        { "Konnektoren Yew Components" }
                    </h1>
                    <a href="catalog.html"
                       target="_blank" rel="noopener noreferrer"
                       style="position: absolute; right: 16px; color: #586069; font-size: 0.8rem; text-decoration: none; padding: 3px 10px; border: 1px solid #ccc; border-radius: 12px; white-space: nowrap;">
                        { "\u{1F4C4} Catalog" }
                    </a>
                </div>
                <div style="flex: 1; overflow: hidden;">
                    <PreviewPage {groups} />
                </div>
                <div>
                    <SelectTheme />
                    <SelectDesign />
                </div>
            </div>
            </GameControllerProvider>
        </I18nProvider>
        </DesignProvider>
        </ThemeProvider>
        </RepositoryProvider>
        </BrowserRouter>
    }
    #[cfg(not(feature = "yew-preview"))]
    html! {
        <I18nProvider config={i18n_config}>
            <Example />
        </I18nProvider>
    }
}
