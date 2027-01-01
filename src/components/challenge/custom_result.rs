use konnektoren_core::challenges::{Custom, CustomChallengeResult};
use yew::prelude::*;

#[cfg(feature = "csr")]
use crate::i18n::I18nLoader;
#[cfg(feature = "csr")]
use crate::prelude::I18nYmlLoader;

#[derive(Properties, Clone, PartialEq)]
pub struct CustomResultComponentProps {
    pub challenge: Custom,
    pub result: CustomChallengeResult,
}

#[function_component(CustomResultComponent)]
pub fn custom_result(props: &CustomResultComponentProps) -> Html {
    let html_content = use_state(|| "".to_string());
    let css_content = use_state(|| "".to_string());
    let js_content = use_state(|| "".to_string());
    let i18n_content = use_state(|| "".to_string());
    let loading = use_state(|| true);

    #[cfg(feature = "csr")]
    let konnektoren_js = {
        use konnektoren_core::konnektoren_js::KonnektorenJs;
        use wasm_bindgen::JsCast;

        use_mut_ref(|| {
            let window = web_sys::window().expect("no global `window` exists");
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

        use_effect_with(props.challenge.id.clone(), move |_| {
            #[cfg(feature = "csr")]
            {
                use crate::prelude::custom::fetch_content;
                use wasm_bindgen_futures::spawn_local;

                spawn_local(async move {
                    let Some(results_html) = &challenge.results_html else {
                        return;
                    };
                    fetch_content(results_html, html_content).await;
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

    // Effect to set up i18n data
    {
        #[cfg(feature = "csr")]
        {
            use crate::prelude::SelectedLanguage;
            let konnektoren_js = konnektoren_js.clone();
            let i18n_content = i18n_content.clone();

            use_effect_with((*i18n_content).clone(), move |content| {
                if !content.is_empty() {
                    let language = SelectedLanguage::default().get();
                    let loader = I18nYmlLoader::new(content);
                    let translations = loader.get(&language.code()).unwrap_or_default();
                    konnektoren_js.borrow_mut().set_i18n_data(translations);
                }
                || ()
            });
        }
    }

    // Effect to set challenge data, result data, and execute JS
    {
        #[cfg(feature = "csr")]
        {
            let konnektoren_js = konnektoren_js.clone();
            let challenge = props.challenge.clone();
            let result = props.result.clone();
            let js_code = (*js_content).clone();
            let loading = loading.clone();

            use_effect_with(((*loading), js_code.clone()), move |_| {
                if !*loading {
                    let js = konnektoren_js.borrow_mut();
                    js.set_challenge_data(challenge);
                    js.set_result_data(result);
                    js.execute_js(&js_code);
                }
                || ()
            });
        }
    }

    // After the hooks: Yew needs the same hooks on every render.
    if props.challenge.results_html.is_none() {
        return html! {
            <div class="custom-result">
                <p>{"No results page available for this challenge."}</p>
            </div>
        };
    }

    let parsed_html = Html::from_html_unchecked(AttrValue::from((*html_content).clone()));

    html! {
        <div class="custom-result">
            <style>
                {(*css_content).clone()}
            </style>
            {parsed_html}
        </div>
    }
}

#[cfg(feature = "yew-preview")]
mod preview {
    use super::*;
    use yew_preview::prelude::*;

    // The files are fetched by URL; data URLs keep the preview self-contained.
    fn props(results_html: Option<&str>) -> CustomResultComponentProps {
        CustomResultComponentProps {
            challenge: Custom {
                id: format!("custom-result-preview-{}", results_html.is_some()),
                name: "Custom challenge".to_string(),
                description: String::new(),
                html: String::new(),
                results_html: results_html.map(str::to_owned),
                css: "data:text/css;charset=utf-8,.custom-result-preview { padding: 1rem; }"
                    .to_string(),
                js: "data:text/javascript;charset=utf-8,".to_string(),
                i18n: None,
                data: serde_json::Value::Null,
                task_ids: None,
                package_url: None,
            },
            result: CustomChallengeResult {
                id: "custom-result-preview".to_string(),
                performance: 0.8,
                data: serde_json::Value::Null,
            },
        }
    }

    yew_preview::create_preview_with_tests!(
        component: CustomResultComponent,
        default_props: props(Some(
            "data:text/html;charset=utf-8,<div class='custom-result-preview'>\
            <h3>Ergebnis</h3><p>8 von 10 richtig</p></div>"
        )),
        variants: [
            ("No results page", props(None)),
        ],
        tests: [
            ("Has result wrapper", has_class("custom-result")),
        ]
    );
}
