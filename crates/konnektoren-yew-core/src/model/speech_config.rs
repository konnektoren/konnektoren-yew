/// Display name for the browser's automatic language-specific voice selection.
pub const DEFAULT_VOICE_NAME: &str = "System default";

/// Settings for speech produced by descendants of a [`SpeechProvider`](crate::providers::SpeechProvider).
#[derive(Clone, Debug, PartialEq)]
pub struct SpeechConfig {
    /// Volume from 0 (muted) to 1 (full volume).
    pub volume: f32,
    /// Browser voice URI, or [`DEFAULT_VOICE_NAME`] for automatic selection.
    /// When omitted, unavailable, or incompatible with the
    /// utterance language, use the browser's language-specific default.
    pub voice: Option<String>,
}

impl Default for SpeechConfig {
    fn default() -> Self {
        Self {
            volume: 0.3,
            voice: Some(DEFAULT_VOICE_NAME.to_owned()),
        }
    }
}

impl SpeechConfig {
    /// Volume clamped to `(0, 1]`, or `None` when muted or not a number.
    pub fn audible_volume(&self) -> Option<f32> {
        let volume = self.volume.clamp(0.0, 1.0);
        (volume.is_finite() && volume > 0.0).then_some(volume)
    }

    /// Chosen voice URI, or `None` for the browser's language-specific default.
    pub fn preferred_voice(&self) -> Option<&str> {
        self.voice
            .as_deref()
            .filter(|voice| *voice != DEFAULT_VOICE_NAME)
    }
}

/// Match primary language subtags so, for example, de-DE can speak de-AT.
pub fn language_matches(voice_language: &str, requested_language: &str) -> bool {
    let voice = voice_language.split('-').next().unwrap_or_default();
    let requested = requested_language.split('-').next().unwrap_or_default();
    !voice.is_empty() && voice.eq_ignore_ascii_case(requested)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(volume: f32, voice: Option<&str>) -> SpeechConfig {
        SpeechConfig {
            volume,
            voice: voice.map(str::to_owned),
        }
    }

    #[test]
    fn audible_volume() {
        assert_eq!(config(0.5, None).audible_volume(), Some(0.5));
        assert_eq!(config(3.0, None).audible_volume(), Some(1.0));
        for volume in [0.0, -1.0, f32::NAN] {
            assert_eq!(config(volume, None).audible_volume(), None);
        }
    }

    #[test]
    fn preferred_voice() {
        assert_eq!(config(0.5, Some("anna")).preferred_voice(), Some("anna"));
        assert_eq!(SpeechConfig::default().preferred_voice(), None);
        assert_eq!(config(0.5, None).preferred_voice(), None);
    }

    #[test]
    fn language_matching() {
        assert!(language_matches("de-AT", "de-DE"));
        assert!(language_matches("DE", "de-DE"));
        assert!(!language_matches("en-US", "de-DE"));
        assert!(!language_matches("", "de-DE"));
    }
}
