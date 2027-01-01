use konnektoren_core::challenges::Custom;
use konnektoren_core::commands::Command;
use konnektoren_core::events::Event;
use yew::prelude::*;

#[derive(Properties, Clone, PartialEq)]
pub struct CustomComponentProps {
    pub challenge: Custom,
    #[prop_or_default]
    pub on_event: Option<Callback<Event>>,
    #[prop_or_default]
    pub on_command: Option<Callback<Command>>,
}

#[function_component(CustomComponent)]
pub fn custom_component(props: &CustomComponentProps) -> Html {
    let html_content = use_state(|| "".to_string());
    let css_content = use_state(|| "".to_string());
    let js_content = use_state(|| "".to_string());
    let i18n_content = use_state(|| "".to_string());
    let loading = use_state(|| true);

    #[cfg(feature = "csr")]
    let konnektoren_js = {
        use konnektoren_core::konnektoren_js::KonnektorenJs;
        use web_sys::window;

        use_mut_ref(|| {
            let window = window().expect("no global `window` exists");
            KonnektorenJs::new(&window)
        })
    };

    // Effect to fetch content when the challenge changes
    {
        let html_content = html_content.clone();
        let css_content = css_content.clone();
        let js_content = js_content.clone();
        let i18n_content = i18n_content.clone();
        let challenge = props.challenge.clone();
        let loading = loading.clone();

        use_effect_with(challenge.clone(), move |_| {
            #[cfg(feature = "csr")]
            {
                use wasm_bindgen_futures::spawn_local;

                spawn_local(async move {
                    fetch_content(&challenge.html, html_content).await;
                    fetch_content(&challenge.css, css_content).await;
                    fetch_content(&challenge.js, js_content).await;
                    if let Some(challenge_i18n) = &challenge.i18n {
                        fetch_content(challenge_i18n, i18n_content).await;
                    }
                    loading.set(false);
                });
            }
            || ()
        });
    }

    // Effect to set up the sendEvent and command callback once on mount
    #[cfg(feature = "csr")]
    {
        let konnektoren_js = konnektoren_js.clone();
        let on_event = props.on_event.clone();
        let on_command = props.on_command.clone();

        use_effect(move || {
            use wasm_bindgen::JsValue;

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

    // Effect to process the loaded content after loading is complete
    #[cfg(feature = "csr")]
    {
        use crate::i18n::I18nLoader;
        use crate::prelude::I18nYmlLoader;
        use crate::prelude::SelectedLanguage;
        let konnektoren_js = konnektoren_js.clone();
        let challenge = props.challenge.clone();
        let js_code = (*js_content).clone();
        let i18n_content = (*i18n_content).clone();
        let loading = *loading;

        use_effect_with(
            (
                loading,
                challenge.clone(),
                js_code.clone(),
                i18n_content.clone(),
            ),
            move |(loading, challenge, js_code, i18n_content)| {
                if !*loading {
                    // Set challenge data
                    konnektoren_js
                        .borrow_mut()
                        .set_challenge_data(challenge.clone());

                    // Set i18n data if available
                    if !i18n_content.is_empty() {
                        let language = SelectedLanguage::default().get();
                        let loader = I18nYmlLoader::new(i18n_content);
                        let translations = loader.get(language.code()).unwrap_or_default();
                        konnektoren_js.borrow_mut().set_i18n_data(translations);
                    }

                    // Execute JS code
                    konnektoren_js.borrow_mut().execute_js(js_code);
                }
                || ()
            },
        );
    }

    // Render the HTML content
    let parsed_html = Html::from_html_unchecked(AttrValue::from((*html_content).clone()));

    html! {
        <div class="custom-challenge">
            <style>
                {(*css_content).clone()}
            </style>
            {parsed_html}
        </div>
    }
}

// Function to fetch content and update the corresponding state
pub async fn fetch_content(path: &str, handle: UseStateHandle<String>) {
    #[cfg(feature = "csr")]
    {
        match fetch_file(path).await {
            Ok(content) => handle.set(content),
            Err(err) => tracing::error!("Failed to fetch the file content of {}: {}", path, err),
        }
    }
}

// Function to fetch a file's content
pub async fn fetch_file(path: &str) -> Result<String, String> {
    #[cfg(feature = "csr")]
    {
        use gloo::net::http::Request;

        let header_value = match path.split('.').next_back() {
            Some("js") => "application/javascript",
            Some("css") => "text/css",
            Some("html") => "text/html",
            Some("yml") => "text/yaml",
            _ => "text/plain",
        };

        let response = Request::get(path)
            .header("Accept", header_value)
            .send()
            .await
            .map_err(|_| format!("Failed to fetch the file {}", path))?;
        if response.status() == 200 {
            response
                .text()
                .await
                .map_err(|_| format!("Failed to read the file content of {}", path))
        } else {
            Err(format!("File not found: {}", path))
        }
    }
    #[cfg(not(feature = "csr"))]
    {
        Err("SSR: Cannot fetch files".to_string())
    }
}

#[cfg(feature = "yew-preview")]
mod preview {
    use super::*;
    use yew_preview::prelude::*;

    // The files are fetched by URL; data URLs keep the preview self-contained.
    yew_preview::create_preview_with_tests!(
        component: CustomComponent,
        default_props: CustomComponentProps {
            challenge: Custom {
                id: "custom-preview".to_string(),
                name: "Custom challenge".to_string(),
                description: "HTML, CSS and JavaScript of its own".to_string(),
                html: "data:text/html;charset=utf-8,<div class='custom-preview'>\
                    <p>Der, die oder das Apfel?</p>\
                    <button id='custom-preview-check'>der</button>\
                    <p id='custom-preview-feedback'></p></div>"
                    .to_string(),
                results_html: None,
                css: "data:text/css;charset=utf-8,.custom-preview { padding: 1rem; } \
                    .custom-preview button { border: 1px solid; padding: 0.25rem 1rem; }"
                    .to_string(),
                js: "data:text/javascript;charset=utf-8,\
                    document.getElementById('custom-preview-check')\
                    ?.addEventListener('click', () => {\
                    document.getElementById('custom-preview-feedback').textContent = 'Richtig!'; });"
                    .to_string(),
                i18n: None,
                data: serde_json::Value::Null,
                task_ids: None,
                package_url: None,
            },
            on_event: None,
            on_command: None,
        },
        variants: [],
        tests: [
            ("Has challenge wrapper", has_class("custom-challenge")),
        ]
    );
}
