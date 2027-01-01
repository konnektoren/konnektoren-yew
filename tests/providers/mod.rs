use konnektoren_yew::model::DefaultSessionInitializer;
use konnektoren_yew::prelude::{
    DesignProvider, GameControllerProvider, I18nProvider, RepositoryProvider, ThemeProvider,
    create_i18n_config,
};
use konnektoren_yew::providers::create_repositories;
use konnektoren_yew::repository::LocalStorage;
use std::sync::Arc;
use yew::prelude::*;

/// The providers the components expect.
#[function_component(Providers)]
pub fn providers(props: &yew::html::ChildrenProps) -> Html {
    let repositories =
        create_repositories(LocalStorage::new(None), Arc::new(DefaultSessionInitializer));
    html! {
        <RepositoryProvider config={repositories}>
            <ThemeProvider>
                <DesignProvider>
                    <I18nProvider config={create_i18n_config()}>
                        <GameControllerProvider>{props.children.clone()}</GameControllerProvider>
                    </I18nProvider>
                </DesignProvider>
            </ThemeProvider>
        </RepositoryProvider>
    }
}
