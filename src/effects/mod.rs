//! This module contains effects that are used in the application.

pub use crate::components::blink_animation;
mod read_text;

pub use blink_animation::BlinkAnimation;
pub use read_text::{ReadText, ReadTextProps};
