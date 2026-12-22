//! The arithmetic of a virtual list, without a browser.

use std::collections::HashMap;
use std::ops::Range;

/// The empty space in and around a list, in px, and how many extra rows are kept mounted.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spacing {
    pub gap: f64,
    pub padding_start: f64,
    pub padding_end: f64,
    /// Rows mounted beyond the visible ones, on either side.
    pub overscan: usize,
}

/// The part of the list on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    /// How far the container is scrolled.
    pub offset: f64,
    pub height: f64,
    /// The furthest it can scroll.
    pub max_offset: f64,
}

/// Which edge of the viewport a row is brought to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    End,
}

/// A size that has just been measured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Resize {
    pub index: usize,
    pub size: f64,
    /// Whether the row had been measured before.
    pub measured: bool,
    /// Whether the user is scrolling up.
    pub backward: bool,
}

/// Where every row is.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    starts: Vec<f64>,
    sizes: Vec<f64>,
    spacing: Spacing,
}

impl Layout {
    /// Rows without a measured size are taken to be `estimate` tall.
    pub fn new(
        count: usize,
        estimate: f64,
        measured: &HashMap<usize, f64>,
        spacing: Spacing,
    ) -> Self {
        let sizes: Vec<f64> = (0..count)
            .map(|index| measured.get(&index).copied().unwrap_or(estimate))
            .collect();
        let mut next = spacing.padding_start;
        let starts = sizes
            .iter()
            .map(|size| {
                let start = next;
                next += size + spacing.gap;
                start
            })
            .collect();
        Self {
            starts,
            sizes,
            spacing,
        }
    }

    pub fn start(&self, index: usize) -> f64 {
        self.starts.get(index).copied().unwrap_or(0.0)
    }

    pub fn size(&self, index: usize) -> f64 {
        self.sizes.get(index).copied().unwrap_or(0.0)
    }

    fn end(&self, index: usize) -> f64 {
        self.start(index) + self.size(index)
    }

    /// Height of the whole list, padding included.
    pub fn total_size(&self) -> f64 {
        let end = match self.starts.len() {
            0 => self.spacing.padding_start,
            count => self.end(count - 1),
        };
        (end + self.spacing.padding_end).max(0.0)
    }

    /// The rows to mount, overscan included.
    pub fn window(&self, offset: f64, height: f64) -> Range<usize> {
        let count = self.starts.len();
        if count == 0 || height == 0.0 {
            return 0..0;
        }
        // The last row starting at or above the top edge.
        let first = self
            .starts
            .partition_point(|&start| start <= offset)
            .saturating_sub(1);
        let below = self.sizes.iter().zip(&self.starts).skip(first);
        let hidden = below
            .take_while(|&(size, start)| start + size < offset + height)
            .count();
        let last = (first + hidden).min(count - 1);
        let overscan = self.spacing.overscan;
        first.saturating_sub(overscan)..(last + overscan + 1).min(count)
    }

    /// Where to scroll so that the row at `index` is in view, moving no further than needed.
    /// `None` when it already is.
    pub fn nearest_edge(&self, index: usize, viewport: Viewport) -> Option<Align> {
        if self.end(index) >= viewport.offset + viewport.height {
            Some(Align::End)
        } else if self.start(index) <= viewport.offset {
            Some(Align::Start)
        } else {
            None
        }
    }

    /// The scroll offset that puts the row at `index` against that edge.
    pub fn aligned_offset(&self, index: usize, align: Align, viewport: Viewport) -> f64 {
        let max = viewport.max_offset;
        let offset = match align {
            Align::Start => self.start(index),
            Align::End if index + 1 == self.starts.len() => max - self.spacing.padding_end,
            Align::End => self.end(index) - viewport.height,
        };
        offset.min(max).max(0.0)
    }

    /// How far to move the scroll offset when a row turns out to have another size, so that what
    /// the user is looking at stays where it is.
    pub fn shift(&self, resize: Resize, offset: f64) -> f64 {
        let Resize {
            index,
            size,
            measured,
            backward,
        } = resize;
        let above = if measured {
            // Only a row entirely above the top edge; one that spans it grows below what the user
            // reads. While scrolling up a correction would make the rows jump.
            self.end(index) <= offset && !backward
        } else {
            // The whole estimate was above the top edge, whichever way the user scrolls.
            self.start(index) < offset
        };
        if above { size - self.size(index) } else { 0.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    const GOLDEN: &str = include_str!("../../../../fixtures/golden/web/virtual-list.json");

    fn golden() -> Value {
        serde_json::from_str(GOLDEN).unwrap()
    }

    fn number(value: &Value) -> f64 {
        value.as_f64().unwrap()
    }

    fn whole(value: &Value) -> usize {
        usize::try_from(value.as_u64().unwrap()).unwrap()
    }

    fn list(value: &Value) -> &[Value] {
        value.as_array().unwrap()
    }

    fn measured(input: &Value) -> HashMap<usize, f64> {
        let sizes = list(&input["measured"]).iter();
        sizes
            .map(|pair| (whole(&pair[0]), number(&pair[1])))
            .collect()
    }

    fn layout(input: &Value) -> Layout {
        let spacing = Spacing {
            gap: number(&input["gap"]),
            padding_start: number(&input["paddingStart"]),
            padding_end: number(&input["paddingEnd"]),
            overscan: whole(&input["overscan"]),
        };
        Layout::new(
            whole(&input["count"]),
            number(&input["estimate"]),
            &measured(input),
            spacing,
        )
    }

    #[test]
    fn mounts_and_places_the_rows_tanstack_virtual_does() {
        let golden = golden();
        for case in list(&golden["layouts"]) {
            let input = &case["input"];
            let layout = layout(input);
            let window = layout.window(number(&input["offset"]), number(&input["outer"]));
            let rows: Vec<_> = window
                .map(|index| (index, layout.start(index), layout.size(index)))
                .collect();
            let expected: Vec<_> = list(&case["items"])
                .iter()
                .map(|row| (whole(&row[0]), number(&row[1]), number(&row[2])))
                .collect();
            assert_eq!(rows, expected, "{input}");
            assert_eq!(layout.total_size(), number(&case["total"]), "{input}");
        }
    }

    #[test]
    fn scrolls_to_a_row_as_tanstack_virtual_does() {
        let golden = golden();
        for case in list(&golden["layouts"]) {
            let input = &case["input"];
            let layout = layout(input);
            let height = number(&input["outer"]);
            let viewport = Viewport {
                offset: number(&input["offset"]),
                height,
                max_offset: (layout.total_size() - height).max(0.0),
            };
            for target in list(&case["scrollTo"]) {
                let index = whole(&target[0]);
                let align = layout.nearest_edge(index, viewport);
                let offset = align.map_or(viewport.offset, |align| {
                    layout.aligned_offset(index, align, viewport)
                });
                assert_eq!(offset, number(&target[1]), "row {index} of {input}");
            }
        }
    }

    #[test]
    fn keeps_the_view_still_as_tanstack_virtual_does() {
        let golden = golden();
        let layout = layout(&golden["grid"]);
        let sizes = measured(&golden["grid"]);
        for case in list(&golden["shifts"]) {
            let index = whole(&case["index"]);
            let resize = Resize {
                index,
                size: number(&case["size"]),
                measured: sizes.contains_key(&index),
                backward: case["backward"].as_bool().unwrap(),
            };
            let shift = layout.shift(resize, number(&case["offset"]));
            assert_eq!(shift, number(&case["shift"]), "{case}");
        }
    }
}
