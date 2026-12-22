use super::config::{GAP, MAX_WIDTH, MIN_ROOM_ABOVE, NAME_SEPARATOR, VIEWPORT_MARGIN};

/// "Sticker | Natus Vincere | Katowice 2014" becomes kind "Sticker" and the rest as the title.
/// A name without a type is all title.
pub fn split_name(name: &str) -> (Option<&str>, &str) {
    match name.split_once(NAME_SEPARATOR) {
        Some((kind, title)) if !kind.is_empty() => (Some(kind), title),
        _ => (None, name),
    }
}

/// The trigger's box in viewport px.
#[derive(Clone, Copy, Debug)]
pub struct Anchor {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Viewport {
    pub width: f64,
    pub height: f64,
}

/// Where the bubble sits in viewport pixels: `left` is its horizontal centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TooltipPlacement {
    pub left: f64,
    pub top: Option<f64>,
    pub bottom: Option<f64>,
}

/// Centres the bubble on the anchor, kept inside the viewport, above it unless cramped.
pub fn place_tooltip(anchor: Anchor, viewport: Viewport) -> TooltipPlacement {
    let width = MAX_WIDTH.min(viewport.width - VIEWPORT_MARGIN * 2.0);
    let half = width / 2.0;
    let centre = (anchor.left + anchor.right) / 2.0;
    let left = centre
        .max(VIEWPORT_MARGIN + half)
        .min(viewport.width - VIEWPORT_MARGIN - half);
    if anchor.top < MIN_ROOM_ABOVE {
        TooltipPlacement {
            left,
            top: Some(anchor.bottom + GAP),
            bottom: None,
        }
    } else {
        TooltipPlacement {
            left,
            top: None,
            bottom: Some(viewport.height - anchor.top + GAP),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Anchor, Viewport, place_tooltip, split_name};

    const VIEWPORT: Viewport = Viewport {
        width: 1000.0,
        height: 800.0,
    };

    fn anchor(left: f64, right: f64, top: f64, bottom: f64) -> Anchor {
        Anchor {
            left,
            right,
            top,
            bottom,
        }
    }

    #[test]
    fn separates_the_type_from_the_readable_name() {
        assert_eq!(
            split_name("Sticker | Natus Vincere | Katowice 2014"),
            (Some("Sticker"), "Natus Vincere | Katowice 2014")
        );
        assert_eq!(split_name("Hot Howl"), (None, "Hot Howl"));
        assert_eq!(split_name(" | Howl"), (None, " | Howl"));
    }

    #[test]
    fn opens_above_and_centres_on_the_anchor() {
        let place = place_tooltip(anchor(480.0, 520.0, 400.0, 420.0), VIEWPORT);
        assert_eq!(
            (place.left, place.top, place.bottom),
            (500.0, None, Some(408.0))
        );
    }

    #[test]
    fn opens_below_when_there_is_no_room_above() {
        let place = place_tooltip(anchor(480.0, 520.0, 20.0, 40.0), VIEWPORT);
        assert_eq!((place.top, place.bottom), (Some(48.0), None));
    }

    #[test]
    fn stays_inside_the_viewport_at_the_edges() {
        assert_eq!(
            place_tooltip(anchor(0.0, 10.0, 400.0, 420.0), VIEWPORT).left,
            148.0
        );
        assert_eq!(
            place_tooltip(anchor(990.0, 1000.0, 400.0, 420.0), VIEWPORT).left,
            852.0
        );
    }
}
