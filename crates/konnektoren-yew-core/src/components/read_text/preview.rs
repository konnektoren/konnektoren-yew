use super::{ReadText, ReadTextProps};
use yew::prelude::*;
use yew_preview::prelude::*;

yew_preview::create_preview!(
    ReadText,
    ReadTextProps {
        text: "Hello, World!".into(),
        lang: "en-US".into(),
    },
    (
        "German",
        ReadTextProps {
            text: "Hallo, Welt!".into(),
            lang: "de-DE".into(),
        }
    ),
);
