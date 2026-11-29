use crate::model::{SpeechConfig, language_matches};
use gloo_timers::callback::Timeout;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{SpeechSynthesis, SpeechSynthesisUtterance, SpeechSynthesisVoice, js_sys::Reflect};

/// Why speech is unavailable. Never shown: `ReadText` stays silent instead.
#[derive(Debug, thiserror::Error)]
enum SpeechError {
    #[error("no browser window")]
    NoWindow,
    #[error("speech synthesis is not supported: `{0}` is missing")]
    Unsupported(&'static str),
    #[error("could not create an utterance")]
    Utterance,
}

// The browser has one speech queue, even with multiple providers.
thread_local! {
    static ACTIVE: RefCell<Option<Rc<()>>> = const { RefCell::new(None) };
}

/// Whether `target[name]` is a function; a missing or throwing property counts as absent.
fn has_function(target: &JsValue, name: &str) -> bool {
    Reflect::get(target, &JsValue::from_str(name)).is_ok_and(|value| value.is_function())
}

/// The browser's speech synthesis, if everything used below exists.
///
/// web-sys does not catch exceptions from `speak`, `cancel` or `getVoices`,
/// so check for them up front: some WebViews leave `speechSynthesis`
/// undefined, others ship an object without these methods.
fn speech_synthesis() -> Result<SpeechSynthesis, SpeechError> {
    let window = web_sys::window().ok_or(SpeechError::NoWindow)?;
    let speech = window
        .speech_synthesis()
        .map_err(|_| SpeechError::Unsupported("speechSynthesis"))?;
    if !has_function(&window, "SpeechSynthesisUtterance") {
        return Err(SpeechError::Unsupported("SpeechSynthesisUtterance"));
    }
    match ["speak", "cancel", "getVoices"]
        .into_iter()
        .find(|name| !has_function(&speech, name))
    {
        Some(name) => Err(SpeechError::Unsupported(name)),
        None => Ok(speech),
    }
}

fn utterance(text: &str, lang: &str, volume: f32) -> Result<SpeechSynthesisUtterance, SpeechError> {
    let utterance =
        SpeechSynthesisUtterance::new_with_text(text).map_err(|_| SpeechError::Utterance)?;
    utterance.set_lang(lang);
    utterance.set_volume(volume);
    Ok(utterance)
}

pub(crate) fn speak(text: &str, lang: &str, config: &SpeechConfig) -> impl FnOnce() + use<> {
    let owner = Rc::new(());
    let scheduled = config
        .audible_volume()
        .filter(|_| !text.trim().is_empty())
        .and_then(|volume| Some((volume, speech_synthesis().ok()?)))
        .map(|(volume, speech)| {
            let synth = speech.clone();
            let owner = owner.clone();
            let (text, lang) = (text.to_owned(), lang.to_owned());
            let voice_uri = config.preferred_voice().map(str::to_owned);
            let timer = Timeout::new(0, move || {
                let Ok(utterance) = utterance(&text, &lang, volume) else {
                    return;
                };
                if let Some(uri) = voice_uri {
                    let voice = synth
                        .get_voices()
                        .iter()
                        .filter_map(|value| value.dyn_into::<SpeechSynthesisVoice>().ok())
                        .find(|voice| {
                            voice.voice_uri() == uri && language_matches(&voice.lang(), &lang)
                        });
                    if let Some(voice) = &voice {
                        utterance.set_voice(Some(voice));
                    }
                }
                synth.cancel();
                synth.speak(&utterance);
                ACTIVE.with(|active| active.replace(Some(owner)));
            });
            (speech, timer)
        });

    move || {
        if let Some((speech, timer)) = scheduled {
            drop(timer);
            let is_active = ACTIVE.with(|active| {
                let mut active = active.borrow_mut();
                if active
                    .as_ref()
                    .is_some_and(|current| Rc::ptr_eq(current, &owner))
                {
                    active.take();
                    true
                } else {
                    false
                }
            });
            if is_active {
                speech.cancel();
            }
        }
    }
}
