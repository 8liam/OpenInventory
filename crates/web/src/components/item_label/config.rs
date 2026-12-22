pub const NAME_SEPARATOR: &str = " | ";

pub const ROOT_CLASS: &str = "flex min-w-0 items-center gap-3";
pub const COMPACT_ROOT_CLASS: &str = "max-sm:gap-2";
pub const COMPACT_THUMB_CLASS: &str = "max-sm:size-8!";
pub const WEAPON_CLASS: &str =
    "mb-0.5 text-[11px] uppercase leading-none tracking-wide text-muted-foreground";
pub const WEAPON_WRAP_CLASS: &str = "break-words whitespace-normal";
pub const WEAPON_TRUNCATE_CLASS: &str = "truncate";

/// How the skin name fits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NameFit {
    /// Truncates to one line, for fixed-height wide table rows.
    Single,
    /// Wraps to two lines, for compact rows sized for it.
    Double,
    Wrap,
    /// Wraps on phones only.
    #[default]
    Responsive,
}

impl NameFit {
    pub const fn name_class(self) -> &'static str {
        match self {
            Self::Single => "truncate leading-tight",
            Self::Double => "break-words leading-tight line-clamp-2 whitespace-normal",
            Self::Wrap => "break-words leading-tight whitespace-normal",
            Self::Responsive => {
                "break-words leading-tight max-md:line-clamp-2 max-md:whitespace-normal md:truncate"
            }
        }
    }
}
