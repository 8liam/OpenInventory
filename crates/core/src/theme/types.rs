use serde::{Deserialize, Serialize};

/// What the user picked; `System` follows the OS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorScheme {
    #[default]
    System,
    Light,
    Dark,
}

impl ColorScheme {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResolvedScheme {
    Light,
    Dark,
}

impl ResolvedScheme {
    pub const ALL: [Self; 2] = [Self::Light, Self::Dark];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PaletteId {
    #[default]
    Default,
    Catppuccin,
    TokyoNight,
    Nord,
    Dracula,
    Gruvbox,
    RosePine,
    Solarized,
    Github,
    One,
}

impl PaletteId {
    pub const ALL: [Self; 10] = [
        Self::Default,
        Self::Catppuccin,
        Self::TokyoNight,
        Self::Nord,
        Self::Dracula,
        Self::Gruvbox,
        Self::RosePine,
        Self::Solarized,
        Self::Github,
        Self::One,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Catppuccin => "catppuccin",
            Self::TokyoNight => "tokyo-night",
            Self::Nord => "nord",
            Self::Dracula => "dracula",
            Self::Gruvbox => "gruvbox",
            Self::RosePine => "rose-pine",
            Self::Solarized => "solarized",
            Self::Github => "github",
            Self::One => "one",
        }
    }
}

/// Declares [`ThemeVariant`] and the custom property each field is written to, so the two cannot
/// drift apart.
macro_rules! theme_tokens {
    ($($(#[$doc:meta])* $field:ident => $property:literal,)+) => {
        /// The colour of every token in one scheme of a palette.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct ThemeVariant {
            $($(#[$doc])* pub $field: &'static str,)+
        }

        impl ThemeVariant {
            /// CSS custom property and value of every token, in the order they are applied.
            pub const fn properties(
                &self,
            ) -> [(&'static str, &'static str); [$($property),+].len()] {
                [$(($property, self.$field)),+]
            }
        }
    };
}

theme_tokens! {
    background => "--background",
    foreground => "--foreground",
    card => "--card",
    muted => "--muted",
    muted_foreground => "--muted-foreground",
    border => "--border",
    input => "--input",
    accent => "--accent",
    accent_foreground => "--accent-foreground",
    accent_strong => "--accent-strong",
    /// Edges of inputs, tracks and checkboxes; at least 3:1 against the card and the page.
    control_border => "--control-border",
    /// A 1px line round accent fills where the fill alone is too faint against the page.
    accent_edge => "--accent-edge",
    /// The same edge for primary buttons.
    primary_edge => "--primary-edge",
    primary => "--primary",
    primary_foreground => "--primary-foreground",
    success => "--success",
    destructive => "--destructive",
    destructive_solid => "--destructive-solid",
    warning => "--warning",
    skeleton => "--skeleton",
    skeleton_highlight => "--skeleton-highlight",
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    pub id: PaletteId,
    pub name: &'static str,
    pub light: ThemeVariant,
    pub dark: ThemeVariant,
}

impl Palette {
    pub const fn variant(&self, scheme: ResolvedScheme) -> &ThemeVariant {
        match scheme {
            ResolvedScheme::Light => &self.light,
            ResolvedScheme::Dark => &self.dark,
        }
    }
}

/// One write to the root element's style. `None` removes the property.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyleProperty {
    pub name: String,
    pub value: Option<String>,
}
