use super::config::{
    AREA_OPACITY, DOT_RADIUS, HAIRLINE_OFFSET, PADDING_LEFT, PADDING_TOP, STROKE_WIDTH,
};
use super::line::Line;
use super::plot::{PLOT_HEIGHT, Plot, hairline};
use crate::theme::Colors;
use gpui::{
    BorderStyle, Bounds, Hsla, LineJoin, PathBuilder, PathStyle, Pixels, Point, StrokeOptions,
    Window, fill, point, px, quad, size,
};
use oi_core::utils::smooth_path::PlotPoint;

#[expect(clippy::cast_possible_truncation, reason = "a place on the screen")]
pub fn at(length: f64) -> Pixels {
    px(length as f32)
}

/// Everything in the chart but its words. `active` is the point under the pointer.
pub fn draw(
    plot: &Plot,
    active: Option<PlotPoint>,
    bounds: Bounds<Pixels>,
    colors: Colors,
    window: &mut Window,
) {
    let place = |PlotPoint { x, y }: PlotPoint| bounds.origin + point(at(x), at(y));
    let vertical = |x: f64| {
        let top = PlotPoint { x, y: PADDING_TOP };
        Bounds::new(place(top), size(px(1.0), at(PLOT_HEIGHT)))
    };
    for tick in &plot.y_ticks {
        let start = PlotPoint {
            x: PADDING_LEFT,
            y: tick.y - HAIRLINE_OFFSET,
        };
        let line = Bounds::new(place(start), size(at(plot.inner_width), px(1.0)));
        window.paint_quad(fill(line, colors.border_strong));
    }
    paint_line(plot, place, colors, window);
    if let Some(dot) = active {
        let line = vertical(hairline(dot.x) - HAIRLINE_OFFSET);
        window.paint_quad(fill(line, colors.foreground));
    }
    if let Some(&dot) = active.as_ref().or(plot.dots.last()) {
        window.paint_quad(marker(place(dot), colors));
    }
}

fn paint_line(
    plot: &Plot,
    place: impl Fn(PlotPoint) -> Point<Pixels>,
    colors: Colors,
    window: &mut Window,
) {
    let (Some(&first), Some(&last)) = (plot.dots.first(), plot.dots.last()) else {
        return;
    };
    let follow = |path: &mut PathBuilder| match &plot.line {
        Line::Curve(steps) => {
            for step in steps {
                let (from, to) = (place(step.control_from), place(step.control_to));
                path.cubic_bezier_to(place(step.to), from, to);
            }
        }
        Line::Straight(dots) => {
            for &dot in dots.iter().skip(1) {
                path.line_to(place(dot));
            }
        }
    };
    let bottom = |dot: PlotPoint| PlotPoint {
        y: PADDING_TOP + PLOT_HEIGHT,
        ..dot
    };
    let mut area = PathBuilder::fill();
    area.move_to(place(first));
    follow(&mut area);
    area.line_to(place(bottom(last)));
    area.line_to(place(bottom(first)));
    area.close();
    paint(area, colors.accent.opacity(AREA_OPACITY), window);

    let line_join = match plot.line {
        Line::Curve(_) => LineJoin::Miter,
        // A sharp corner would reach past the point it is at.
        Line::Straight(_) => LineJoin::Bevel,
    };
    let mut line = PathBuilder::default().with_style(PathStyle::Stroke(StrokeOptions {
        line_width: STROKE_WIDTH,
        line_join,
        ..StrokeOptions::default()
    }));
    line.move_to(place(first));
    follow(&mut line);
    paint(line, colors.accent_ink, window);
}

fn paint(path: PathBuilder, color: Hsla, window: &mut Window) {
    match path.build() {
        Ok(path) => window.paint_path(path, color),
        Err(error) => tracing::error!(%error, "a line of the chart was not drawn"),
    }
}

/// A ring around the point, filled with the card's colour.
fn marker(center: Point<Pixels>, colors: Colors) -> gpui::PaintQuad {
    let radius = px(DOT_RADIUS + STROKE_WIDTH / 2.0);
    let bounds = Bounds::centered_at(center, size(radius * 2.0, radius * 2.0));
    quad(
        bounds,
        radius,
        colors.card,
        px(STROKE_WIDTH),
        colors.accent_ink,
        BorderStyle::Solid,
    )
}
