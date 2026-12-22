//! Rules that say where items belong, what they would move, and the button that does it.

mod config;
mod panel;
mod rules;
mod run;

pub use panel::{Organised, OrganiserPanel};

use super::text::{paragraph, text};
use crate::theme::{TypeScale, colors};
use gpui::{App, Div, FontWeight, prelude::*};

/// The name of a part of the organiser.
pub(super) fn heading(words: &'static str) -> Div {
    text(words).font_weight(FontWeight::MEDIUM)
}

/// Something small to know about a part.
pub(super) fn note(words: &'static str, cx: &App) -> Div {
    paragraph(words, None)
        .type_xs()
        .text_color(colors(cx).muted_foreground)
}
