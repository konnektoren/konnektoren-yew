use crate::model::{SpeechConfig, language_matches};
use gloo_timers::callback::Timeout;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{
    SpeechSynthesisUtterance,
    js_sys::{Array, Function, Reflect},
};

type ErrorHandler = (SpeechSynthesisUtterance, Closure<dyn FnMut(JsValue)>);

// The browser has one speech queue, even with multiple providers.
thread_local! {
    static ACTIVE: RefCell<Option<Rc<()>>> = const { RefCell::new(None) };
}

fn property(target: &JsValue, name: &str) -> Result<JsValue, JsValue> {
    Reflect::get(target, &JsValue::from_str(name))
}

fn call(target: &JsValue, name: &str, args: &[JsValue]) -> Result<JsValue, JsValue> {
    let function: Function = property(target, name)?.dyn_into()?;
    function.apply(target, &args.iter().cloned().collect::<Array>())
}

fn warn(message: &str) {
    if let Some(window) = web_sys::window()
        && let Ok(console) = property(&window, "console")
    {
        let _ = call(&console, "warn", &[JsValue::from_str(message)]);
    }
}

fn set(target: &JsValue, name: &str, value: &JsValue) -> Result<(), JsValue> {
    if Reflect::set(target, &JsValue::from_str(name), value)? {
        Ok(())
    } else {
        Err(JsValue::from_str("property assignment failed"))
    }
}

fn synthesis() -> Result<JsValue, JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("no window"))?;
    let speech = property(&window, "speechSynthesis")?;
    if speech.is_null() || speech.is_undefined() {
        return Err(JsValue::from_str("speech synthesis unavailable"));
    }
    Ok(speech)
}

pub(crate) fn speak(text: &str, lang: &str, config: &SpeechConfig) -> impl FnOnce() + use<> {
    let owner = Rc::new(());
    // Keep the error callback alive until the component is unmounted.
    let on_error: Rc<RefCell<Option<ErrorHandler>>> = Rc::default();
    let scheduled = config
        .audible_volume()
        .filter(|_| !text.trim().is_empty())
        .and_then(|volume| {
            let speech = match synthesis() {
                Ok(speech) => speech,
                Err(_) => {
                    warn("ReadText: speech synthesis unavailable");
                    return None;
                }
            };
            let synth = speech.clone();
            let owner = owner.clone();
            let on_error = on_error.clone();
            let (text, lang) = (text.to_owned(), lang.to_owned());
            let voice_uri = config.preferred_voice().map(str::to_owned);
            let timer = Timeout::new(0, move || {
                let result = (|| -> Result<(), JsValue> {
                    let utterance = SpeechSynthesisUtterance::new_with_text(&text)?;
                    set(&utterance, "lang", &JsValue::from_str(&lang))?;
                    set(&utterance, "volume", &JsValue::from_f64(f64::from(volume)))?;
                    let callback = Closure::<dyn FnMut(JsValue)>::new(|event: JsValue| {
                        let error = property(&event, "error")
                            .ok()
                            .and_then(|value| value.as_string());
                        match error.as_deref() {
                            Some("canceled" | "interrupted") => {}
                            Some(code) => {
                                warn(&format!("ReadText: speech playback failed ({code})"))
                            }
                            None => warn("ReadText: speech playback failed (unknown error)"),
                        }
                    });
                    set(&utterance, "onerror", callback.as_ref())?;
                    *on_error.borrow_mut() = Some((utterance.clone(), callback));
                    if let Some(uri) = voice_uri {
                        match call(&synth, "getVoices", &[]) {
                            Ok(voices) if Array::is_array(&voices) => {
                                for voice in Array::from(&voices).iter() {
                                    let voice_uri = property(&voice, "voiceURI")
                                        .ok()
                                        .and_then(|v| v.as_string());
                                    let voice_lang =
                                        property(&voice, "lang").ok().and_then(|v| v.as_string());
                                    if voice_uri.as_deref() == Some(&uri)
                                        && voice_lang
                                            .as_deref()
                                            .is_some_and(|v| language_matches(v, &lang))
                                    {
                                        if set(&utterance, "voice", &voice).is_err() {
                                            warn("ReadText: preferred voice unavailable");
                                        }
                                        break;
                                    }
                                }
                            }
                            _ => warn("ReadText: could not list voices"),
                        }
                    }
                    // A failed cancel should not prevent a new utterance from being attempted.
                    if call(&synth, "cancel", &[]).is_err() {
                        warn("ReadText: could not cancel previous speech");
                    }
                    call(&synth, "speak", &[utterance.into()])?;
                    ACTIVE.with(|active| active.replace(Some(owner)));
                    Ok(())
                })();
                if result.is_err() {
                    warn("ReadText: could not start speech");
                }
            });
            Some((speech, timer))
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
            if is_active && call(&speech, "cancel", &[]).is_err() {
                warn("ReadText: could not cancel speech");
            }
        }
        // Detach before dropping the callback, even if cancellation failed.
        if let Some((utterance, callback)) = on_error.borrow_mut().take()
            && set(&utterance, "onerror", &JsValue::NULL).is_err()
        {
            // A broken implementation may retain the handler; keep it callable.
            callback.forget();
        }
    }
}
