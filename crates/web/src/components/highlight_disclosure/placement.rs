use super::config::{GAP, MIN_ROOM_BELOW, VIEWPORT_MARGIN, WIDTH};
use crate::dom::px;

/// The parts of a box that matter here, in viewport px.
#[derive(Clone, Copy, Debug)]
pub struct Trigger {
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

/// The room to open in: the viewport's width, and the page content's top and bottom inside it.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    pub width: f64,
    pub height: f64,
    pub ceiling: f64,
    pub floor: f64,
}

/// The edge of the panel that sits against the trigger, as its distance from that viewport edge.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Edge {
    Top(f64),
    Bottom(f64),
}

/// Where the open panel sits, in viewport px (it is `position: fixed`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    left: f64,
    width: f64,
    edge: Edge,
    max_height: f64,
}

impl Placement {
    /// Right-aligns the panel to its trigger, below it or (when cramped) above, inside the
    /// viewport horizontally and inside the page content (clear of the header and bottom nav)
    /// vertically.
    pub fn beside(trigger: Trigger, room: Room) -> Self {
        let width = WIDTH.min(room.width - VIEWPORT_MARGIN * 2.0);
        let left = (trigger.right - width)
            .max(VIEWPORT_MARGIN)
            .min(room.width - width - VIEWPORT_MARGIN);
        let below = room.floor - trigger.bottom - GAP - VIEWPORT_MARGIN;
        let above = trigger.top - room.ceiling - GAP - VIEWPORT_MARGIN;
        let (edge, max_height) = if below < MIN_ROOM_BELOW && above > below {
            (Edge::Bottom(room.height - trigger.top + GAP), above)
        } else {
            (Edge::Top(trigger.bottom + GAP), below)
        };
        Self {
            left,
            width,
            edge,
            max_height,
        }
    }

    /// The panel's inline style.
    pub fn style(&self) -> String {
        let edge = match self.edge {
            Edge::Top(top) => format!("top: {}", px(top)),
            Edge::Bottom(bottom) => format!("bottom: {}", px(bottom)),
        };
        format!(
            "left: {}; width: {}; {edge}; max-height: {}",
            px(self.left),
            px(self.width),
            px(self.max_height),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Placement, Room, Trigger};

    const ROOM: Room = Room {
        width: 1000.0,
        height: 800.0,
        ceiling: 50.0,
        floor: 760.0,
    };

    fn style(right: f64, top: f64, room: Room) -> String {
        let bottom = top + 20.0;
        Placement::beside(Trigger { right, top, bottom }, room).style()
    }

    #[test]
    fn opens_below_with_its_right_edge_on_the_triggers() {
        assert_eq!(
            style(600.0, 100.0, ROOM),
            "left: 312px; width: 288px; top: 126px; max-height: 626px"
        );
    }

    #[test]
    fn opens_above_only_when_cramped_below_and_roomier_above() {
        assert_eq!(
            style(600.0, 600.0, ROOM),
            "left: 312px; width: 288px; bottom: 206px; max-height: 536px"
        );
        let low = Room {
            floor: 250.0,
            ..ROOM
        };
        assert_eq!(
            style(600.0, 100.0, low),
            "left: 312px; width: 288px; top: 126px; max-height: 116px"
        );
    }

    #[test]
    fn stays_inside_a_narrow_viewport() {
        let phone = Room {
            width: 280.0,
            ..ROOM
        };
        assert!(style(270.0, 100.0, phone).starts_with("left: 8px; width: 264px;"));
        assert!(style(100.0, 100.0, ROOM).starts_with("left: 8px; width: 288px;"));
    }
}
