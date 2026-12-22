//! The value checks of tailwind-merge's `validators.ts`, without a regex engine.

/// What an arbitrary `[value]` or `(--variable)` stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Any,
    FamilyName,
    Image,
    Length,
    Number,
    Position,
    Shadow,
    Size,
    Weight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Check {
    Any,
    AnyNonArbitrary,
    /// `1/2`.
    Fraction,
    Integer,
    /// `@container/name`, on the whole class.
    NamedContainerQuery,
    Number,
    Percent,
    /// `md`, `3xl`.
    TshirtSize,
    /// `[value]` or `[label:value]`.
    Value(Kind),
    /// `(--variable)` or `(label:--variable)`.
    Variable(Kind),
}

const COLOR_FUNCTIONS: [&str; 12] = [
    "rgb",
    "rgba",
    "hsl",
    "hsla",
    "hwb",
    "lab",
    "lch",
    "oklab",
    "oklch",
    "color-mix",
    "color",
    "light-dark",
];
const IMAGE_FUNCTIONS: [&str; 11] = [
    "url",
    "image",
    "image-set",
    "cross-fade",
    "element",
    "linear-gradient",
    "radial-gradient",
    "conic-gradient",
    "repeating-linear-gradient",
    "repeating-radial-gradient",
    "repeating-conic-gradient",
];
const MATH_FUNCTIONS: [&str; 4] = ["calc", "min", "max", "clamp"];
const LENGTH_UNITS: [&str; 44] = [
    "%", "px", "em", "rem", "vh", "vw", "vi", "vb", "vmin", "vmax", "svh", "svw", "svi", "svb",
    "svmin", "svmax", "dvh", "dvw", "dvi", "dvb", "dvmin", "dvmax", "lvh", "lvw", "lvi", "lvb",
    "lvmin", "lvmax", "pt", "pc", "in", "cm", "mm", "cap", "ch", "ex", "lh", "rlh", "cqw", "cqh",
    "cqi", "cqb", "cqmin", "cqmax",
];
const TSHIRT_SIZES: [&str; 5] = ["xs", "sm", "md", "lg", "xl"];
const CONTAINER: &str = "@container";
/// Container types that can come before the name, as in `@container-size/sidebar`.
const NAMED_CONTAINER_TYPES: [&str; 3] = ["/", "-size/", "-normal/"];

impl Check {
    pub(super) fn matches(self, value: &str) -> bool {
        match self {
            Self::Any => true,
            Self::AnyNonArbitrary => {
                !Self::Value(Kind::Any).matches(value) && !Self::Variable(Kind::Any).matches(value)
            }
            Self::Fraction => value
                .split_once('/')
                .is_some_and(|(top, bottom)| is_plain_decimal(top) && is_plain_decimal(bottom)),
            Self::Integer => js_number(value).is_some_and(|number| number.fract() == 0.0),
            Self::NamedContainerQuery => value.strip_prefix(CONTAINER).is_some_and(|rest| {
                NAMED_CONTAINER_TYPES
                    .iter()
                    .any(|kind| rest.strip_prefix(kind).is_some_and(|name| !name.is_empty()))
            }),
            Self::Number => js_number(value).is_some(),
            Self::Percent => value
                .strip_suffix('%')
                .is_some_and(|number| js_number(number).is_some()),
            Self::TshirtSize => TSHIRT_SIZES.iter().any(|size| {
                value
                    .strip_suffix(size)
                    .is_some_and(|scale| scale.is_empty() || is_plain_decimal(scale))
            }),
            Self::Value(kind) => match labelled(value, '[', ']') {
                Some((Some(label), _)) => kind.accepts_label(label),
                Some((None, content)) => kind.accepts_value(content),
                None => false,
            },
            Self::Variable(kind) => match labelled(value, '(', ')') {
                Some((Some(label), _)) => kind.accepts_label(label),
                Some((None, _)) => matches!(kind, Kind::Any | Kind::Shadow | Kind::Weight),
                None => false,
            },
        }
    }
}

impl Kind {
    fn accepts_label(self, label: &str) -> bool {
        match self {
            Self::Any => true,
            Self::FamilyName => label == "family-name",
            Self::Image => matches!(label, "image" | "url"),
            Self::Length => label == "length",
            Self::Number => label == "number",
            Self::Position => matches!(label, "position" | "percentage"),
            Self::Shadow => label == "shadow",
            Self::Size => matches!(label, "length" | "size" | "bg-size"),
            Self::Weight => matches!(label, "number" | "weight"),
        }
    }

    fn accepts_value(self, value: &str) -> bool {
        match self {
            Self::Any | Self::Weight => true,
            Self::FamilyName | Self::Position | Self::Size => false,
            Self::Image => is_call(value, &IMAGE_FUNCTIONS),
            Self::Length => is_length(value) && !is_call(value, &COLOR_FUNCTIONS),
            Self::Number => js_number(value).is_some(),
            Self::Shadow => is_shadow(value),
        }
    }
}

/// Splits `[label:value]` (or the same in parentheses) into its label, if any, and its content.
fn labelled(value: &str, open: char, close: char) -> Option<(Option<&str>, &str)> {
    let content = value.strip_prefix(open)?.strip_suffix(close)?;
    if content.is_empty() {
        return None;
    }
    let label = content.split_once(':').filter(|(label, rest)| {
        !rest.is_empty()
            && !label.is_empty()
            && !label.starts_with('-')
            && label
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    });
    Some(label.map_or((None, content), |(label, rest)| (Some(label), rest)))
}

fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Digits with at most one inner point: `2`, `2.5`.
fn is_plain_decimal(text: &str) -> bool {
    match text.split_once('.') {
        Some((whole, fraction)) => is_digits(whole) && is_digits(fraction),
        None => is_digits(text),
    }
}

/// `Number(value)` in JavaScript for text without spaces, or `None` for NaN and empty text.
fn js_number(value: &str) -> Option<f64> {
    for (prefix, radix) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        let digits = value
            .get(..2)
            .filter(|start| start.eq_ignore_ascii_case(prefix));
        if digits.is_some() {
            let digits = &value[2..];
            let is_number = !digits.is_empty() && digits.chars().all(|c| c.is_digit(radix));
            // Any integer will do: callers only ask whether it is a number, and a whole one.
            return is_number.then_some(0.0);
        }
    }
    let unsigned = value.trim_start_matches(['+', '-']);
    // Rust also reads "inf", "nan" and other spellings of them.
    if unsigned.starts_with(|c: char| c.is_ascii_alphabetic()) && unsigned != "Infinity" {
        return None;
    }
    value.parse().ok()
}

/// Whether `value` is one call to a function in `names`, with something in the parentheses.
fn is_call(value: &str, names: &[&str]) -> bool {
    value
        .split_once('(')
        .is_some_and(|(name, rest)| names.contains(&name) && rest.len() > 1 && rest.ends_with(')'))
}

fn starts_with_length_unit(text: &str) -> bool {
    LENGTH_UNITS.iter().any(|unit| text.starts_with(unit))
}

fn has_math_call(value: &str) -> bool {
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    MATH_FUNCTIONS.iter().any(|name| {
        value.match_indices(name).any(|(start, _)| {
            let content = value[start + name.len()..].strip_prefix('(');
            !value[..start].ends_with(is_word)
                && content
                    .and_then(|content| content.rfind(')'))
                    .is_some_and(|end| end > 0)
        })
    })
}

/// A number with a unit anywhere inside, a maths function, or a plain zero.
fn is_length(value: &str) -> bool {
    let has_unit = value
        .match_indices(|c: char| c.is_ascii_digit())
        .any(|(index, _)| starts_with_length_unit(&value[index + 1..]));
    has_unit || value == "0" || has_math_call(value)
}

/// What is left after a shadow offset (`0`, `1px`, `-.5rem`) at the start of `text`.
fn skip_offset(text: &str) -> Option<&str> {
    let text = text.strip_prefix('-').unwrap_or(text);
    let digits = |text: &str| text.bytes().take_while(u8::is_ascii_digit).count();
    let whole = digits(text);
    let fraction = text[whole..].strip_prefix('.').map_or(0, digits);
    let number = if fraction > 0 {
        whole + 1 + fraction
    } else {
        whole
    };
    let unit = text[number..]
        .bytes()
        .take_while(u8::is_ascii_lowercase)
        .count();
    if number > 0 && unit > 0 {
        return Some(&text[number + unit..]);
    }
    text.strip_prefix('0')
}

/// Starts with two offsets, after an optional `inset`: `inset_0_1px_…`.
fn is_shadow(value: &str) -> bool {
    skip_offset(value.strip_prefix("inset_").unwrap_or(value))
        .and_then(|rest| rest.strip_prefix('_'))
        .and_then(skip_offset)
        .is_some()
}
