/// What the cells of a column need: with every line broken wherever it may be, and with none.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Need {
    pub least: f32,
    pub most: f32,
}

impl Need {
    /// Enough for this cell too.
    pub fn and(self, other: Self) -> Self {
        Self {
            least: self.least.max(other.least),
            most: self.most.max(other.most),
        }
    }

    pub fn wider(self, by: f32) -> Self {
        Self {
            least: self.least + by,
            most: self.most + by,
        }
    }
}

/// How wide a browser makes the columns of a table that is `width` wide. Room to spare is shared
/// in proportion to what they need; with too little, they give way as far as they can break, and
/// past that the table is wider than its box.
pub fn column_widths<const N: usize>(needs: [Need; N], width: f32) -> [f32; N] {
    let least: f32 = needs.iter().map(|need| need.least).sum();
    let most: f32 = needs.iter().map(|need| need.most).sum();
    if width >= most {
        return needs.map(|need| need.most / most * width);
    }
    if width <= least {
        return needs.map(|need| need.least);
    }
    let share = (width - least) / (most - least);
    needs.map(|need| need.least + (need.most - need.least) * share)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEEDS: [Need; 2] = [
        Need {
            least: 100.0,
            most: 300.0,
        },
        Need {
            least: 50.0,
            most: 100.0,
        },
    ];

    #[test]
    fn spare_room_is_shared_in_proportion() {
        assert_eq!(column_widths(NEEDS, 800.0), [600.0, 200.0]);
    }

    #[test]
    fn columns_give_way_as_far_as_they_can() {
        assert_eq!(column_widths(NEEDS, 275.0), [200.0, 75.0]);
        assert_eq!(column_widths(NEEDS, 100.0), [100.0, 50.0]);
    }
}
