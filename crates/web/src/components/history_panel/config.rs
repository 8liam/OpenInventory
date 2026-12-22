use oi_core::items::dashboard_types::HistoryPoint;

const DAY_MS: i64 = 86_400_000;

/// How far back the chart reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryRange {
    Day,
    Week,
    Month,
    Quarter,
    YearToDate,
    All,
}

/// The stretch of time a range covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RangeWindow {
    Last(i64),
    YearToDate,
    Everything,
}

impl HistoryRange {
    pub const ALL: [Self; 6] = [
        Self::Day,
        Self::Week,
        Self::Month,
        Self::Quarter,
        Self::YearToDate,
        Self::All,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Day => "1D",
            Self::Week => "1W",
            Self::Month => "1M",
            Self::Quarter => "3M",
            Self::YearToDate => "YTD",
            Self::All => "All time",
        }
    }

    pub const fn window(self) -> RangeWindow {
        match self {
            Self::Day => RangeWindow::Last(DAY_MS),
            Self::Week => RangeWindow::Last(7 * DAY_MS),
            Self::Month => RangeWindow::Last(30 * DAY_MS),
            Self::Quarter => RangeWindow::Last(90 * DAY_MS),
            Self::YearToDate => RangeWindow::YearToDate,
            Self::All => RangeWindow::Everything,
        }
    }
}

/// Which value the chart draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistorySeries {
    Total,
    Inventory,
    Storage,
}

impl HistorySeries {
    pub const ALL: [Self; 3] = [Self::Total, Self::Inventory, Self::Storage];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Total => "Total",
            Self::Inventory => "Inventory",
            Self::Storage => "Storage units",
        }
    }

    pub const fn value(self, point: &HistoryPoint) -> f64 {
        match self {
            Self::Total => point.total_value,
            Self::Inventory => point.inventory_value,
            Self::Storage => point.storage_value,
        }
    }
}

/// The file formats the history downloads in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryFormat {
    Csv,
    Json,
}

impl HistoryFormat {
    pub const ALL: [Self; 2] = [Self::Csv, Self::Json];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Csv => "CSV",
            Self::Json => "JSON",
        }
    }

    pub const fn extension(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Json => "json",
        }
    }

    pub const fn mime_type(self) -> &'static str {
        match self {
            Self::Csv => "text/csv;charset=utf-8",
            Self::Json => "application/json;charset=utf-8",
        }
    }
}

pub const DEFAULT_RANGE: HistoryRange = HistoryRange::All;
pub const DEFAULT_SERIES: HistorySeries = HistorySeries::Total;
/// Fewer points than this and a line says nothing.
pub const MIN_POINTS: usize = 2;
pub const EMPTY: &str = "Not enough history in this range yet.";
pub const FILENAME: &str = "openinventory-value-history";
pub const ICON_SIZE: u32 = 12;

pub const ROOT_CLASS: &str = "pb-3 pt-4";
pub const TOOLBAR_CLASS: &str = "mb-3 flex flex-wrap items-center justify-between gap-2";
pub const PILLS_CLASS: &str = "flex flex-wrap gap-1.5";
pub const DOWNLOADS_CLASS: &str = "flex gap-1.5";
pub const EMPTY_CLASS: &str = "py-16 text-center text-muted-foreground";
