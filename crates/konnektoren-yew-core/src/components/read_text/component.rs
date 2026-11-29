#[cfg(feature = "csr")]
use super::browser;
#[cfg(feature = "csr")]
use crate::model::SpeechConfig;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ReadTextProps {
    pub text: String,
    #[prop_or_else(|| "en-US".to_owned())]
    pub lang: String,
}

/// Speaks the text while mounted, using the nearest provider or default settings.
#[function_component(ReadText)]
pub fn read_text(props: &ReadTextProps) -> Html {
    #[cfg(feature = "csr")]
    {
        let config = use_context::<SpeechConfig>().unwrap_or_default();
        use_effect_with(
            (props.text.clone(), props.lang.clone(), config),
            |(text, lang, config)| browser::speak(text, lang, config),
        );
    }

    #[cfg(not(feature = "csr"))]
    let _ = props;

    Html::default()
}
