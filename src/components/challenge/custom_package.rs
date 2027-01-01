use konnektoren_core::challenges::{Custom, Package, PackageReader};
use konnektoren_core::commands::Command;
use konnektoren_core::events::Event;
use yew::prelude::*;

#[derive(Properties, Clone, PartialEq)]
pub struct CustomPackageComponentProps {
    pub challenge: Custom,
    #[prop_or_default]
    pub on_command: Option<Callback<Command>>,
    #[prop_or_default]
    pub on_event: Option<Callback<Event>>,
}

#[function_component(CustomPackageComponent)]
pub fn custom_package_component(props: &CustomPackageComponentProps) -> Html {
    #[cfg(feature = "csr")]
    {
        use konnektoren_core::konnektoren_js::KonnektorenJs;
        use wasm_bindgen::JsValue;
        use web_sys::window;

        let package = use_state(|| None::<Package>);
        let loading = use_state(|| true);
        let error = use_state(|| None::<String>);

        let konnektoren_js = {
            use_mut_ref(|| {
                let window = window().expect("no global `window` exists");
                KonnektorenJs::new(&window)
            })
        };

        // Effect to load the package
        {
            let package = package.clone();
            let challenge = props.challenge.clone();
            let loading = loading.clone();
            let error = error.clone();

            use_effect_with(challenge.clone(), move |_| {
                if let Some(package_url) = &challenge.package_url {
                    let package_url = package_url.clone();

                    wasm_bindgen_futures::spawn_local(async move {
                        match PackageReader::download(&package_url).await {
                            Ok(package_data) => match PackageReader::read(&package_data) {
                                Ok(loaded_package) => {
                                    package.set(Some(loaded_package));
                                    loading.set(false);
                                }
                                Err(e) => {
                                    let err_msg = format!("Failed to read package: {}", e);
                                    tracing::error!("{}", err_msg);
                                    error.set(Some(err_msg));
                                    loading.set(false);
                                }
                            },
                            Err(e) => {
                                let err_msg = format!(
                                    "Failed to download package from {}: {}",
                                    package_url, e
                                );
                                tracing::error!("{}", err_msg);
                                error.set(Some(err_msg));
                                loading.set(false);
                            }
                        }
                    });
                } else {
                    error.set(Some("No package URL specified".to_string()));
                    loading.set(false);
                }

                || ()
            });
        }

        // Effect to set up the sendEvent callback once on mount
        {
            let konnektoren_js = konnektoren_js.clone();
            let on_event = props.on_event.clone();
            let on_command = props.on_command.clone();

            use_effect(move || {
                let on_event = on_event.clone();
                let on_command = on_command.clone();
                konnektoren_js
                    .borrow_mut()
                    .expose_send_event(move |event: JsValue| {
                        if let Some(on_event_callback) = &on_event {
                            let event: Event = event.try_into().unwrap();
                            on_event_callback.emit(event);
                        }
                    });
                konnektoren_js
                    .borrow_mut()
                    .expose_execute_command(move |command: JsValue| {
                        if let Some(on_command_callback) = &on_command {
                            let command: Command = command.try_into().unwrap();
                            on_command_callback.emit(command);
                        }
                    });

                || ()
            });
        }

        // Effect to process the loaded package after loading is complete
        {
            use crate::i18n::I18nLoader;
            use crate::prelude::I18nYmlLoader;
            use crate::prelude::SelectedLanguage;

            let konnektoren_js = konnektoren_js.clone();
            let package = package.clone();
            let loading = loading.clone();

            use_effect_with(
                (loading.clone(), package.clone()),
                move |(loading, package)| {
                    if !**loading {
                        if let Some(loaded_package) = &**package {
                            // Set challenge data
                            if let Some(custom_challenge) = loaded_package.get_custom_challenge() {
                                konnektoren_js
                                    .borrow_mut()
                                    .set_challenge_data(custom_challenge);
                            }

                            // Set i18n data if available
                            if let Some(i18n_content) =
                                loaded_package.get_file_as_string("i18n.yml")
                            {
                                let language = SelectedLanguage::default().get();
                                let loader = I18nYmlLoader::new(i18n_content.as_str());
                                let translations = loader.get(language.code()).unwrap_or_default();
                                konnektoren_js.borrow_mut().set_i18n_data(translations);
                            }

                            // Execute JS code
                            if let Some(js_content) = loaded_package.get_js_file() {
                                konnektoren_js.borrow_mut().execute_js(js_content.as_str());
                            }
                        }
                    }
                    || ()
                },
            );
        }

        // Render the HTML content
        return html! {
            <div class="custom-package-challenge">
                if *loading {
                    <p>{"Loading package..."}</p>
                } else if let Some(err) = &*error {
                    <div class="error-message">
                        <h3>{"Error Loading Package"}</h3>
                        <p>{err}</p>
                    </div>
                } else if let Some(loaded_package) = &*package {
                    if let Some(html_content) = loaded_package.get_html_file() {
                        <div>
                            if let Some(css_content) = loaded_package.get_css_file() {
                                <style>
                                    {css_content}
                                </style>
                            }
                            {Html::from_html_unchecked(AttrValue::from(html_content))}
                        </div>
                    } else {
                        <p>{"Error: HTML content not found in package"}</p>
                    }
                } else {
                    <p>{"Error: Failed to load package"}</p>
                }
            </div>
        };
    }

    #[cfg(not(feature = "csr"))]
    {
        // Placeholder for SSR/SSG - Custom package requires browser APIs and async package loading
        html! {
            <div class="custom-package-challenge" />
        }
    }
}

#[cfg(feature = "yew-preview")]
mod preview {
    use super::*;
    use yew_preview::prelude::*;

    // Without a package: a real one has to be downloaded as a ZIP file.
    yew_preview::create_preview_with_tests!(
        component: CustomPackageComponent,
        default_props: CustomPackageComponentProps {
            challenge: Custom {
                package_url: None,
                ..Custom::default()
            },
            on_command: None,
            on_event: None,
        },
        variants: [],
        tests: [
            ("Has package wrapper", has_class("custom-package-challenge")),
        ]
    );
}
