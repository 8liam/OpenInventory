use super::checkbox::Checked;
use gpui::Context;
use std::collections::HashSet;

/// Which rows are ticked, by their keys. A list, its grid and the bar above them share one.
#[derive(Debug, Default)]
pub struct Selection {
    keys: HashSet<String>,
    /// The row ticked last. A click with Shift goes from there.
    anchor: Option<String>,
}

impl Checked {
    /// The box that stands for `all` rows, of which so many are ticked.
    pub fn of(ticked: usize, all: usize) -> Self {
        match ticked {
            0 => Self::No,
            ticked if ticked == all => Self::Yes,
            _ => Self::Some,
        }
    }
}

impl Selection {
    pub fn contains(&self, key: &str) -> bool {
        self.keys.contains(key)
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// How many of `keys` are ticked.
    pub fn count<'a>(&self, keys: impl Iterator<Item = &'a str>) -> usize {
        if self.keys.is_empty() {
            return 0;
        }
        keys.filter(|key| self.contains(key)).count()
    }

    /// Ticks or unticks the row at `index` of `keys`, which are all rows in the order they are
    /// shown. With `extend` it ticks every row from the one pressed last to this one, both
    /// included. A row that is ticked but not shown any more loses its tick, so nothing is moved
    /// that the user does not see.
    pub fn press<'a>(
        &mut self,
        index: usize,
        keys: impl Iterator<Item = &'a str> + Clone,
        extend: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(key) = keys.clone().nth(index) else {
            return;
        };
        let anchor = self.anchor.as_deref().filter(|_| extend);
        let anchor = anchor.and_then(|anchor| keys.clone().position(|key| key == anchor));
        let shown = keys.clone().filter(|key| self.keys.contains(*key));
        self.keys = shown.map(str::to_owned).collect();
        if let Some(anchor) = anchor {
            let (first, last) = (anchor.min(index), anchor.max(index));
            let between = keys.skip(first).take(last - first + 1);
            self.keys.extend(between.map(str::to_owned));
        } else {
            if !self.keys.remove(key) {
                self.keys.insert(key.to_owned());
            }
            self.anchor = Some(key.to_owned());
        }
        cx.notify();
    }

    /// Ticks these rows and no others.
    pub fn set<'a>(&mut self, keys: impl IntoIterator<Item = &'a str>, cx: &mut Context<Self>) {
        self.keys = keys.into_iter().map(str::to_owned).collect();
        self.anchor = None;
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.set([], cx);
    }
}
