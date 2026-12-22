use gpui::{
    App, DevicePixels, ElementId, IntoElement, Pixels, RenderImage, SharedString, Size, SvgSize,
    Window, div, img, prelude::*, size,
};
use std::sync::Arc;

/// An SVG in its own colours, which an [`icon`](super::icon::icon) does not keep. It fills the
/// element around it.
#[derive(IntoElement)]
pub struct SvgPicture {
    id: ElementId,
    svg: SharedString,
    size: Size<Pixels>,
}

impl SvgPicture {
    /// `size` is how large it is drawn, for as many pixels as that needs.
    pub fn new(
        id: impl Into<ElementId>,
        svg: impl Into<SharedString>,
        width: Pixels,
        height: Pixels,
    ) -> Self {
        Self {
            id: id.into(),
            svg: svg.into(),
            size: size(width, height),
        }
    }
}

/// The pixels, kept for as long as they are on screen.
#[derive(Default)]
struct Drawn {
    svg: SharedString,
    size: Size<DevicePixels>,
    pixels: Option<Arc<RenderImage>>,
}

impl Drawn {
    fn new(svg: SharedString, size: Size<DevicePixels>, cx: &App) -> Self {
        let renderer = cx.svg_renderer();
        let drawn = renderer
            .parse_svg(svg.as_bytes())
            .and_then(|parsed| renderer.render_parsed(&parsed, SvgSize::ExactSize(size)));
        let pixels = drawn
            .inspect_err(|error| tracing::error!(%error, "a drawing is unreadable"))
            .ok();
        Self { svg, size, pixels }
    }
}

impl RenderOnce for SvgPicture {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, svg, size } = self;
        let size = size.to_device_pixels(window.scale_factor());
        let kept = window.use_keyed_state(id, cx, |_, cx| {
            // The window keeps what it was given to draw until it is told otherwise.
            cx.on_release(|drawn: &mut Drawn, cx| {
                if let Some(pixels) = drawn.pixels.take() {
                    cx.drop_image(pixels, None);
                }
            })
            .detach();
            Drawn::default()
        });
        let is_current = {
            let kept = kept.read(cx);
            kept.svg == svg && kept.size == size
        };
        if !is_current {
            let drawn = Drawn::new(svg, size, cx);
            let old = kept.update(cx, |kept, _| std::mem::replace(kept, drawn).pixels);
            if let Some(old) = old {
                cx.drop_image(old, Some(window));
            }
        }
        let pixels = kept.read(cx).pixels.clone();
        div()
            .size_full()
            .children(pixels.map(|pixels| img(pixels).size_full()))
    }
}
