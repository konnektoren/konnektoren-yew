use crate::i18n::use_i18n;
use crate::providers::use_profile_repository;
use konnektoren_core::prelude::PlayerProfile;
use yew::prelude::*;

#[function_component(ProfileConfigComponent)]
pub fn profile_config_component() -> Html {
    let profile_repository = use_profile_repository();
    let i18n = use_i18n();
    let profile = use_state(PlayerProfile::default);
    let name = use_state(|| profile.name.clone());

    #[cfg(feature = "csr")]
    {
        use crate::repository::PROFILE_STORAGE_KEY;
        let profile = profile.clone();
        let name = name.clone();
        let profile_repository = profile_repository.clone();
        use_effect_with((), move |_| {
            wasm_bindgen_futures::spawn_local(async move {
                if let Ok(Some(loaded_profile)) =
                    profile_repository.get_profile(PROFILE_STORAGE_KEY).await
                {
                    profile.set(loaded_profile.clone());
                    name.set(loaded_profile.name);
                }
            });
            || ()
        });
    }

    let on_name_change = {
        let name = name.clone();
        Callback::from(move |e: InputEvent| {
            #[cfg(feature = "csr")]
            {
                use web_sys::HtmlInputElement;
                let input: HtmlInputElement = e.target_unchecked_into();
                name.set(input.value());
            }
        })
    };

    let on_save = {
        let name = name.clone();
        let profile = profile.clone();
        let profile_repository = profile_repository.clone();
        Callback::from(move |_| {
            #[cfg(feature = "csr")]
            {
                use crate::repository::PROFILE_STORAGE_KEY;
                let mut updated_profile = (*profile).clone();
                updated_profile.name = (*name).clone();

                wasm_bindgen_futures::spawn_local({
                    let profile_repository = profile_repository.clone();
                    let profile = profile.clone();
                    let updated_profile = updated_profile.clone();
                    async move {
                        if profile_repository
                            .update_profile(PROFILE_STORAGE_KEY, &updated_profile)
                            .await
                            .is_ok()
                        {
                            profile.set(updated_profile);
                        }
                    }
                });
            }
        })
    };

    let has_changes = {
        let name = name.clone();
        let initial_name = profile.name.clone();
        move || *name != initial_name
    };

    let save_button = if has_changes() {
        html! {
            <button onclick={on_save}>{ i18n.t("Save") }</button>
        }
    } else {
        html! {}
    };

    html! {
        <div class="profile-config">
            <h2>{ i18n.t("Player Profile") }</h2>
            <label for="name">{ i18n.t("Name") }</label>
            <input id="name" type="text" value={(*name).clone()} oninput={on_name_change} />
            { save_button }
        </div>
    }
}

#[cfg(feature = "yew-preview")]
mod preview {
    use super::*;
    use yew_preview::prelude::*;
    use yew_preview::test_utils::{exists, has_class, has_text};

    yew_preview::create_preview_with_tests!(
        component: ProfileConfigComponent,
        default_props: (),
        variants: [],
        tests: [
            ("Has profile-config wrapper", has_class("profile-config")),
            ("Shows Player Profile heading", has_text("Player Profile")),
            ("Has name input field", exists("<input")),
            ("Has name label", has_text("Name")),
        ]
    );
}
