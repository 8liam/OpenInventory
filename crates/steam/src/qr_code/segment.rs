//! Splits text into numeric, alphanumeric and byte parts the way npm `qrcode` does, including
//! where that is not the shortest split.

use qrcodegen::{QrSegment, Version};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Numeric,
    Alphanumeric,
    Byte,
}

impl Mode {
    fn of(character: char) -> Self {
        match character {
            '0'..='9' => Self::Numeric,
            'A'..='Z' | ' ' | '$' | '%' | '*' | '+' | '-' | '.' | '/' | ':' => Self::Alphanumeric,
            _ => Self::Byte,
        }
    }

    /// Every mode that can hold a part of this mode, tightest first.
    fn alternatives(self) -> &'static [Self] {
        match self {
            Self::Numeric => &[Self::Numeric, Self::Alphanumeric, Self::Byte],
            Self::Alphanumeric => &[Self::Alphanumeric, Self::Byte],
            Self::Byte => &[Self::Byte],
        }
    }

    fn data_bits(self, length: usize) -> usize {
        match self {
            Self::Numeric => (length * 10).div_ceil(3),
            Self::Alphanumeric => (length * 11).div_ceil(2),
            Self::Byte => length * 8,
        }
    }

    /// Mode indicator and character count.
    fn header_bits(self, version: Version) -> usize {
        let (small, medium, large) = match self {
            Self::Numeric => (10, 12, 14),
            Self::Alphanumeric => (9, 11, 13),
            Self::Byte => (8, 16, 16),
        };
        4 + match version.value() {
            ..=9 => small,
            10..=26 => medium,
            _ => large,
        }
    }

    fn encode(self, text: &str) -> QrSegment {
        match self {
            Self::Numeric => QrSegment::make_numeric(text),
            Self::Alphanumeric => QrSegment::make_alphanumeric(text),
            Self::Byte => QrSegment::make_bytes(text.as_bytes()),
        }
    }
}

/// Runs of characters that share their tightest mode.
fn split(text: &str) -> Vec<(Mode, &str)> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut characters = text.char_indices().peekable();
    while let Some((at, character)) = characters.next() {
        let mode = Mode::of(character);
        if characters
            .peek()
            .is_none_or(|&(_, next)| Mode::of(next) != mode)
        {
            let end = at + character.len_utf8();
            parts.push((mode, &text[start..end]));
            start = end;
        }
    }
    parts
}

pub(super) fn raw_segments(text: &str) -> Vec<QrSegment> {
    split(text)
        .into_iter()
        .map(|(mode, part)| mode.encode(part))
        .collect()
}

/// A part in one of its possible modes.
struct Node {
    mode: Mode,
    /// npm's running length of the segment ending here. It is shared by all paths through the
    /// node, so costs can be off by a few bits. Kept, because it decides the split.
    counted: usize,
    /// Cost of stepping here from each node of the part before.
    costs: Vec<usize>,
}

fn layers(parts: &[(Mode, &str)], version: Version) -> Vec<Vec<Node>> {
    let mut layers: Vec<Vec<Node>> = Vec::with_capacity(parts.len());
    for &(tightest, part) in parts {
        let mut layer = Vec::new();
        for &mode in tightest.alternatives() {
            let length = part.len();
            let fresh = mode.header_bits(version) + mode.data_bits(length);
            let costs = layers.last_mut().map_or_else(
                || vec![fresh],
                |before| {
                    before
                        .iter_mut()
                        .map(|from| step(from, mode, length, fresh))
                        .collect()
                },
            );
            layer.push(Node {
                mode,
                counted: 0,
                costs,
            });
        }
        layers.push(layer);
    }
    layers
}

fn step(from: &mut Node, mode: Mode, length: usize, fresh: usize) -> usize {
    if from.mode != mode {
        from.counted = length;
        return fresh;
    }
    let before = from.counted;
    from.counted += length;
    mode.data_bits(before + length) - mode.data_bits(before)
}

/// The cheapest mode for each part. Dijkstra, because among equal paths the order in which it
/// visits nodes decides.
fn cheapest_modes(layers: &[Vec<Node>]) -> Vec<Mode> {
    struct Visit {
        cost: usize,
        layer: usize,
        node: usize,
    }
    let mut best: Vec<Vec<Option<(usize, usize)>>> =
        layers.iter().map(|layer| vec![None; layer.len()]).collect();
    let mut open = std::collections::VecDeque::new();
    let mut last = None;
    let mut relax =
        |open: &mut std::collections::VecDeque<Visit>, from: usize, layer: usize, base| {
            for (node, target) in layers[layer].iter().enumerate() {
                let cost = base + target.costs[from];
                if best[layer][node].is_none_or(|(known, _)| cost < known) {
                    best[layer][node] = Some((cost, from));
                    let at = open.partition_point(|visit: &Visit| visit.cost <= cost);
                    open.insert(at, Visit { cost, layer, node });
                }
            }
        };
    if !layers.is_empty() {
        relax(&mut open, 0, 0, 0);
    }
    while let Some(Visit { cost, layer, node }) = open.pop_front() {
        if layer + 1 < layers.len() {
            relax(&mut open, node, layer + 1, cost);
        } else if last.is_none_or(|(known, _)| cost < known) {
            last = Some((cost, node));
        }
    }
    let mut node = last.map_or(0, |(_, node)| node);
    let mut modes = Vec::with_capacity(layers.len());
    for (layer, best) in layers.iter().zip(&best).rev() {
        modes.push(layer[node].mode);
        node = best[node].map_or(0, |(_, from)| from);
    }
    modes.reverse();
    modes
}

pub(super) fn optimised_segments(text: &str, version: Version) -> Vec<QrSegment> {
    let parts = split(text);
    let modes = cheapest_modes(&layers(&parts, version));
    let mut merged: Vec<(Mode, String)> = Vec::new();
    for (&(_, part), mode) in parts.iter().zip(modes) {
        match merged.last_mut() {
            Some((last, joined)) if *last == mode => joined.push_str(part),
            _ => merged.push((mode, part.to_owned())),
        }
    }
    merged
        .into_iter()
        .map(|(mode, part)| mode.encode(&part))
        .collect()
}
