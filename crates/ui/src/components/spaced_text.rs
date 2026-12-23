use super::text::named;
use gpui::{
    App, Bounds, Div, Element, ElementId, FontWeight, GlobalElementId, Hsla, InspectorElementId,
    LayoutId, Pixels, ShapedLine, SharedString, Style, TextAlign, TextRun, Window, point,
    prelude::*, px, relative, size,
};
use std::panic::Location;

/// Some letters of a [`SpacedText`]. Lengths are in ems of the piece's own size.
#[derive(Clone)]
pub struct Piece {
    pub text: SharedString,
    /// The surrounding text's colour without one.
    pub color: Option<Hsla>,
    /// Letter spacing.
    pub tracking: f32,
    /// The size, as a part of the surrounding text's.
    pub scale: f32,
    /// How far above the line the piece stands.
    pub raise: f32,
    /// Room after the piece.
    pub gap: f32,
}

impl Piece {
    pub fn new(text: impl Into<SharedString>, tracking: f32) -> Self {
        Self {
            text: text.into(),
            color: None,
            tracking,
            scale: 1.0,
            raise: 0.0,
            gap: 0.0,
        }
    }

    pub fn colored(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

/// One line of letter-spaced text, in the surrounding style. GPUI has no letter spacing, so each
/// letter is shaped and placed on its own. That loses kerning, which spaced text hardly shows.
pub struct SpacedText {
    pieces: Vec<Piece>,
    /// Ends in an ellipsis where its parent ends, instead of running on.
    ends_in_ellipsis: bool,
}

/// `content` with letter spacing, in ems.
pub fn spaced(content: impl Into<SharedString>, tracking: f32) -> Div {
    let content = content.into();
    named(&content)
        .flex_none()
        .child(SpacedText::new([Piece::new(content.clone(), tracking)]))
}

/// The same, as wide as its parent at most.
pub fn spaced_truncated(content: impl Into<SharedString>, tracking: f32) -> Div {
    let content = content.into();
    let text = SpacedText::new([Piece::new(content.clone(), tracking)]);
    named(&content).min_w(px(0.0)).child(SpacedText {
        ends_in_ellipsis: true,
        ..text
    })
}

/// The small capitals above a section.
pub fn kicker(content: &str, color: Hsla) -> Div {
    const TRACKING: f32 = 0.08;
    const SIZE: Pixels = px(11.0);
    const LINE: Pixels = px(16.0);
    spaced(content.to_uppercase(), TRACKING)
        .text_size(SIZE)
        .line_height(LINE)
        .font_weight(FontWeight::MEDIUM)
        .text_color(color)
}

impl SpacedText {
    pub fn new(pieces: impl IntoIterator<Item = Piece>) -> Self {
        Self {
            pieces: pieces.into_iter().collect(),
            ends_in_ellipsis: false,
        }
    }
}

/// A shaped letter, and where it goes from the start of the line and its baseline.
pub struct Letter {
    shape: ShapedLine,
    x: Pixels,
    raise: Pixels,
}

fn letters(pieces: &[Piece], window: &Window) -> (Vec<Letter>, Pixels) {
    let style = window.text_style();
    let font_size = style.font_size.to_pixels(window.rem_size());
    let mut x = px(0.0);
    let mut letters = Vec::new();
    for piece in pieces {
        let em = font_size * piece.scale;
        for letter in piece.text.chars() {
            let run = TextRun {
                color: piece.color.unwrap_or(style.color),
                ..style.to_run(letter.len_utf8())
            };
            let text = SharedString::from(letter.to_string());
            let shape = window.text_system().shape_line(text, em, &[run], None);
            let width = shape.width();
            letters.push(Letter {
                shape,
                x,
                raise: em * piece.raise,
            });
            x += width + em * piece.tracking;
        }
        x += em * piece.gap;
    }
    (letters, x)
}

/// Replaces the letters that do not fit in `width` with an ellipsis.
fn truncate(letters: &mut Vec<Letter>, width: Pixels, window: &Window) {
    let end = |letter: &Letter| letter.x + letter.shape.width();
    // The box may be rounded down to whole pixels.
    if letters
        .last()
        .is_none_or(|last| end(last) <= width + px(1.0))
    {
        return;
    }
    let (ellipsis, room) = self::letters(&[Piece::new("\u{2026}", 0.0)], window);
    let fitting = letters
        .iter()
        .take_while(|letter| end(letter) + room <= width)
        .count();
    let x = letters.get(fitting).map_or(px(0.0), |next| next.x);
    letters.truncate(fitting);
    letters.extend(ellipsis.into_iter().map(|dots| Letter { x, ..dots }));
}

impl Element for SpacedText {
    type RequestLayoutState = Vec<Letter>;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Vec<Letter>) {
        let (letters, width) = letters(&self.pieces, window);
        let height = window.text_style().line_height_in_pixels(window.rem_size());
        let mut style = Style {
            size: size(width.max(px(0.0)).into(), height.into()),
            flex_shrink: 0.0,
            ..Style::default()
        };
        if self.ends_in_ellipsis {
            style.max_size.width = relative(1.0).into();
        }
        (window.request_layout(style, [], cx), letters)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Vec<Letter>,
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        letters: &mut Vec<Letter>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.ends_in_ellipsis {
            truncate(letters, bounds.size.width, window);
        }
        let tallest = |height: fn(&ShapedLine) -> Pixels| {
            let heights = letters.iter().map(|letter| height(&letter.shape));
            heights.fold(px(0.0), Pixels::max)
        };
        let (ascent, descent) = (tallest(|line| line.ascent), tallest(|line| line.descent));
        let baseline = bounds.top() + (bounds.size.height - ascent - descent) / 2.0 + ascent;
        for Letter { shape, x, raise } in letters {
            let origin = point(bounds.left() + *x, baseline - *raise - shape.ascent);
            let height = shape.ascent + shape.descent;
            if let Err(error) = shape.paint(origin, height, TextAlign::Left, None, window, cx) {
                tracing::error!(%error, "a letter was not drawn");
            }
        }
    }
}
