use super::config::{GAP, MAX_LIST_HEIGHT, VIEWPORT_MARGIN};

/// The trigger's box in viewport px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor {
    pub left: f64,
    pub top: f64,
    pub bottom: f64,
    pub width: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    pub width: f64,
    pub height: f64,
}

/// Which side of the trigger the list hangs from, as a distance from that edge of the viewport.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    Top(f64),
    Bottom(f64),
}

/// Where the open list sits, in viewport pixels (it is `position: fixed`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SelectPlacement {
    pub left: f64,
    pub width: f64,
    pub edge: Edge,
    pub max_height: f64,
}

impl SelectPlacement {
    pub fn css(&self) -> String {
        let (side, distance) = match self.edge {
            Edge::Top(distance) => ("top", distance),
            Edge::Bottom(distance) => ("bottom", distance),
        };
        format!(
            "left: {}px; width: {}px; {side}: {distance}px",
            self.left, self.width
        )
    }
}

/// Below the trigger, unless there is more room above and the list needs it.
pub fn place(anchor: Anchor, viewport: Viewport, min_width: f64) -> SelectPlacement {
    let below = viewport.height - anchor.bottom - VIEWPORT_MARGIN - GAP;
    let above = anchor.top - VIEWPORT_MARGIN - GAP;
    let open_up = below < MAX_LIST_HEIGHT && above > below;
    let max_height = MAX_LIST_HEIGHT.min(if open_up { above } else { below });
    let width = anchor
        .width
        .max(min_width)
        .min(viewport.width - VIEWPORT_MARGIN * 2.0);
    let left = anchor.left.min(viewport.width - width - VIEWPORT_MARGIN);
    let edge = if open_up {
        Edge::Bottom(viewport.height - anchor.top + GAP)
    } else {
        Edge::Top(anchor.bottom + GAP)
    };
    SelectPlacement {
        left,
        width,
        edge,
        max_height,
    }
}

#[cfg(test)]
mod tests {
    use super::{Anchor, Edge, Viewport, place};

    const VIEWPORT: Viewport = Viewport {
        width: 1000.0,
        height: 800.0,
    };

    fn at(left: f64, top: f64) -> Anchor {
        Anchor {
            left,
            top,
            bottom: top + 32.0,
            width: 120.0,
        }
    }

    #[test]
    fn hangs_below_the_trigger_at_least_as_wide_as_asked() {
        let placed = place(at(100.0, 200.0), VIEWPORT, 176.0);
        assert_eq!(placed.edge, Edge::Top(238.0));
        assert_eq!(
            (placed.left, placed.width, placed.max_height),
            (100.0, 176.0, 280.0)
        );
        assert_eq!(placed.css(), "left: 100px; width: 176px; top: 238px");
    }

    #[test]
    fn opens_up_when_there_is_more_room_there() {
        let placed = place(at(100.0, 700.0), VIEWPORT, 176.0);
        assert_eq!(placed.edge, Edge::Bottom(106.0));
        assert_eq!(placed.max_height, 280.0);
    }

    #[test]
    fn stays_below_and_shrinks_when_above_is_tighter_still() {
        let short = Viewport {
            width: 1000.0,
            height: 300.0,
        };
        let placed = place(at(100.0, 80.0), short, 176.0);
        assert_eq!(placed.edge, Edge::Top(118.0));
        assert_eq!(placed.max_height, 174.0);
    }

    #[test]
    fn keeps_inside_the_right_edge_and_a_narrow_window() {
        assert_eq!(place(at(950.0, 200.0), VIEWPORT, 176.0).left, 816.0);
        let phone = Viewport {
            width: 320.0,
            height: 800.0,
        };
        let placed = place(at(100.0, 200.0), phone, 400.0);
        assert_eq!((placed.left, placed.width), (8.0, 304.0));
    }
}
