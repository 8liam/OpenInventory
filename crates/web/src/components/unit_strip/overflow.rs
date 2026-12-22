use super::config::TOLERANCE;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

/// How much of the strip lies beyond each edge of its scroll area.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Overflow {
    /// Cards cut off by (or past) the right edge.
    pub after: usize,
    /// Cards cut off by (or past) the left edge.
    pub before: usize,
}

/// The cards, in order.
pub fn cards(scroller: &Element) -> impl Iterator<Item = HtmlElement> + use<> {
    let first = scroller.first_element_child();
    std::iter::successors(first, Element::next_element_sibling)
        .filter_map(|card| card.dyn_into().ok())
}

/// The cards that are not fully inside the scroll area's visible width: those before it, and
/// those after.
fn cards_outside(scroller: &HtmlElement) -> (Vec<HtmlElement>, Vec<HtmlElement>) {
    let (mut before, mut after) = (Vec::new(), Vec::new());
    if scroller.scroll_width() <= scroller.client_width() + TOLERANCE {
        return (before, after);
    }
    let left = scroller.scroll_left();
    let right = left + scroller.client_width();
    for card in cards(scroller) {
        let start = card.offset_left() - scroller.offset_left();
        let end = start + card.offset_width();
        if end > right + TOLERANCE {
            after.push(card);
        } else if start < left - TOLERANCE {
            before.push(card);
        }
    }
    (before, after)
}

pub fn measure_overflow(scroller: &HtmlElement) -> Overflow {
    let (before, after) = cards_outside(scroller);
    Overflow {
        after: after.len(),
        before: before.len(),
    }
}

/// The first card cut off at the right edge: the one "+N more" should bring into view.
pub fn first_card_after(scroller: &HtmlElement) -> Option<HtmlElement> {
    cards_outside(scroller).1.into_iter().next()
}
