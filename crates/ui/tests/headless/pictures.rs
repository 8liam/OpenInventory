//! Which item pictures stay in memory.

use crate::harness::Stage;
use gpui::{Context, IntoElement, Render, TestAppContext, Window, div, img, prelude::*, px};
use oi_core::theme::ResolvedScheme;
use oi_ui::platform::{Picture, PictureCache, PictureSource, use_picture};
use std::ops::Range;

const WINDOW: (f32, f32) = (400.0, 400.0);
const SIDE: u32 = 8;
const BYTES: u64 = 256;

fn source(number: usize) -> PictureSource {
    PictureSource {
        url: format!("https://cdn.steamstatic.com/{number}.png").into(),
        width: SIDE,
        height: SIDE,
        is_dark: false,
    }
}

/// Some pictures of a long list, like the rows in view.
struct Strip {
    shown: Range<usize>,
    /// How many of them were there when it was last drawn.
    loaded: usize,
}

impl Render for Strip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pictures: Vec<_> = self
            .shown
            .clone()
            .filter_map(|number| use_picture(&source(number), window, cx)?.ok())
            .collect();
        self.loaded = pictures.len();
        div().children(
            pictures
                .into_iter()
                .map(|picture| img(picture).size(px(8.0))),
        )
    }
}

fn kept(stage: &mut Stage<Strip>, numbers: Range<usize>) -> Vec<usize> {
    stage.cx.update(|_, cx| {
        numbers
            .filter(|number| cx.has_asset::<Picture>(&source(*number)))
            .collect()
    })
}

fn show(stage: &mut Stage<Strip>, shown: Range<usize>) {
    stage.update(|strip, _, cx| {
        strip.shown = shown;
        cx.notify();
    });
}

#[gpui::test]
fn pictures_scrolled_away_are_let_go_and_come_back(cx: &mut TestAppContext) {
    // Room for eight, with four in view.
    cx.update(|cx| cx.set_global(PictureCache::with_limit(8 * BYTES)));
    let mut stage = Stage::new(WINDOW, ResolvedScheme::Light, cx, |_, _| Strip {
        shown: 0..4,
        loaded: 0,
    });
    assert_eq!(kept(&mut stage, 0..20), [0, 1, 2, 3]);
    show(&mut stage, 4..8);
    assert_eq!(kept(&mut stage, 0..20), [0, 1, 2, 3, 4, 5, 6, 7]);
    show(&mut stage, 8..12);
    assert_eq!(kept(&mut stage, 0..20), [4, 5, 6, 7, 8, 9, 10, 11]);
    show(&mut stage, 0..4);
    assert_eq!(kept(&mut stage, 0..20), [0, 1, 2, 3, 8, 9, 10, 11]);
    assert_eq!(stage.update(|strip, _, _| strip.loaded), 4);
}
