//! tailwind-merge 3.7's default class groups: which utilities set the same property.
//!
//! The app's own tokens need no entries. A theme colour such as `text-accent-ink` lands in the
//! colour group because any name does, and `font-mono` in the family group the same way.

mod borders;
mod effects;
mod layout;
mod masks;
mod typography;

use super::checks::Check::{self, Value, Variable};
use super::checks::Kind;

/// Classes that belong to one group. Order matters between rules with the same prefix: the first
/// check that passes decides.
pub(super) struct Rule {
    pub groups: Groups,
    /// Suffixes matched exactly, separated by spaces. [`BARE`] is the prefix on its own.
    pub words: &'static str,
    /// Tried on what follows the prefix when no exact class matches.
    pub checks: &'static [Check],
}

pub(super) enum Groups {
    /// One group and the prefix its classes start with (empty for whole class names).
    One {
        id: &'static str,
        prefix: &'static str,
    },
    /// Groups named after their own prefix, separated by spaces.
    NamedByPrefix(&'static str),
}

/// Stands for the prefix without a suffix, such as `rounded` or `border`.
pub(super) const BARE: &str = ".";

const fn rule(
    id: &'static str,
    prefix: &'static str,
    words: &'static str,
    checks: &'static [Check],
) -> Rule {
    Rule {
        groups: Groups::One { id, prefix },
        words,
        checks,
    }
}

const fn same(groups: &'static str, words: &'static str, checks: &'static [Check]) -> Rule {
    Rule {
        groups: Groups::NamedByPrefix(groups),
        words,
        checks,
    }
}

pub(super) fn all() -> impl Iterator<Item = &'static Rule> {
    [
        layout::RULES,
        typography::RULES,
        borders::RULES,
        masks::RULES,
        effects::RULES,
    ]
    .into_iter()
    .flatten()
}

const POSITION_WORDS: &str = "center top bottom left right top-left left-top top-right right-top \
     bottom-right right-bottom bottom-left left-bottom";
const SIZE_WORDS: &str = "auto full dvw dvh lvw lvh svw svh min max fit px";

const ARBITRARY: &[Check] = &[Variable(Kind::Any), Value(Kind::Any)];
const COLOR: &[Check] = &[Check::Any];
const NUMBER: &[Check] = &[Check::Number, Variable(Kind::Any), Value(Kind::Any)];
const INTEGER: &[Check] = &[Check::Integer, Variable(Kind::Any), Value(Kind::Any)];
const FRACTION: &[Check] = &[
    Check::Fraction,
    Check::Number,
    Variable(Kind::Any),
    Value(Kind::Any),
];
const SIZED: &[Check] = &[Check::TshirtSize, Variable(Kind::Any), Value(Kind::Any)];
const INLINE_SIZE: &[Check] = &[
    Check::TshirtSize,
    Check::Fraction,
    Check::Number,
    Variable(Kind::Any),
    Value(Kind::Any),
];
const LINE_WIDTH: &[Check] = &[Check::Number, Variable(Kind::Length), Value(Kind::Length)];
const GRADIENT_POSITION: &[Check] = &[Check::Percent, Variable(Kind::Length), Value(Kind::Length)];
const MASK_POSITION: &[Check] = &[
    Check::Number,
    Check::Percent,
    Variable(Kind::Position),
    Value(Kind::Position),
];
const SHADOW: &[Check] = &[
    Check::TshirtSize,
    Variable(Kind::Shadow),
    Value(Kind::Shadow),
];
