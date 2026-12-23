use super::fonts;
use gpui::{FontFeatures, FontWeight, Styled, px};
use std::sync::Arc;

const TABULAR: &str = "tnum";
const LINING: &str = "lnum";

/// The text sizes of the design, each with its line height. A line is a whole number of pixels
/// high, because GPUI rounds it anyway.
pub trait TypeScale: Styled {
    /// The page's own size.
    fn type_body(self) -> Self {
        self.text_size(px(13.0)).line_height(px(19.0))
    }

    fn type_xs(self) -> Self {
        self.text_size(px(12.0)).line_height(px(16.0))
    }

    fn type_sm(self) -> Self {
        self.text_size(px(14.0)).line_height(px(20.0))
    }

    fn type_lg(self) -> Self {
        self.text_size(px(18.0)).line_height(px(28.0))
    }

    /// A card's own title, and the logo.
    fn type_title(self) -> Self {
        self.text_size(px(15.0)).line_height(px(22.0))
    }

    fn type_tab(self) -> Self {
        self.text_size(px(10.0)).line_height(px(15.0))
    }

    /// Numbers in the interface font, all as wide as each other.
    fn tabular(self) -> Self {
        self.font_features(tabular_features())
    }

    fn mono(self) -> Self {
        self.font_family(fonts::MONO)
    }

    /// Money set like a ledger.
    fn figure(self) -> Self {
        self.font_family(fonts::DISPLAY)
            .font_weight(FontWeight::NORMAL)
            .font_features(figure_features())
    }
}

impl<T: Styled> TypeScale for T {}

pub fn tabular_features() -> FontFeatures {
    features(&[TABULAR])
}

pub fn figure_features() -> FontFeatures {
    features(&[LINING, TABULAR])
}

fn features(names: &[&str]) -> FontFeatures {
    FontFeatures(Arc::new(
        names.iter().map(|name| ((*name).to_owned(), 1)).collect(),
    ))
}
