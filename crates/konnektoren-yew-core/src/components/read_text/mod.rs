//! Text-to-speech via the browser's `speechSynthesis`.
//!
//! [`ReadText`] speaks its text while mounted, using the nearest
//! [`SpeechConfig`](crate::model::SpeechConfig) provider or default settings.
//! On platforms without (working) speech support it stays silent.
#[cfg(feature = "csr")]
mod browser;
mod component;
#[cfg(feature = "yew-preview")]
mod preview;

pub use component::{ReadText, ReadTextProps};
