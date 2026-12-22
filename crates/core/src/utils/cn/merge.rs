//! tailwind-merge's algorithm: walk the classes from the right and drop each one whose group a
//! later class already set under the same modifiers.

use std::collections::HashSet;

use super::conflicts::conflicting_groups;
use super::lookup::{Group, class_group};

const IMPORTANT: char = '!';
/// The one group whose class can mean something else with its postfix: `@container/name`.
const POSTFIX_LOOKUP_GROUP: Group<'static> = Group::Utility("container-type");

/// Modifiers whose position changes the selector. Arbitrary variants (`[&>a]`) count too.
const ORDER_SENSITIVE_MODIFIERS: [&str; 12] = [
    "*",
    "**",
    "after",
    "backdrop",
    "before",
    "details-content",
    "file",
    "first-letter",
    "first-line",
    "marker",
    "placeholder",
    "selection",
];

struct ParsedClass<'a> {
    modifiers: Vec<&'a str>,
    is_important: bool,
    base: &'a str,
    /// Where `/…` starts in `base`, when it has a postfix.
    postfix: Option<usize>,
}

fn parse_class(class: &str) -> ParsedClass<'_> {
    let mut modifiers = Vec::new();
    let mut start = 0;
    let mut postfix = None;
    let (mut brackets, mut parentheses) = (0_i32, 0_i32);
    for (index, character) in class.char_indices() {
        match character {
            ':' if brackets == 0 && parentheses == 0 => {
                modifiers.push(&class[start..index]);
                start = index + 1;
            }
            '/' if brackets == 0 && parentheses == 0 => postfix = Some(index),
            '[' => brackets += 1,
            ']' => brackets -= 1,
            '(' => parentheses += 1,
            ')' => parentheses -= 1,
            _ => {}
        }
    }
    let with_mark = &class[start..];
    let without_mark = with_mark
        .strip_suffix(IMPORTANT)
        .or_else(|| with_mark.strip_prefix(IMPORTANT));
    ParsedClass {
        modifiers,
        is_important: without_mark.is_some(),
        base: without_mark.unwrap_or(with_mark),
        // Measured before the mark goes, so a leading "!" leaves it one too far, as in
        // tailwind-merge.
        postfix: postfix
            .filter(|index| *index > start)
            .map(|index| index - start),
    }
}

fn group_of<'a>(parsed: &ParsedClass<'a>) -> Option<Group<'a>> {
    let full = || class_group(parsed.base);
    let Some(postfix) = parsed.postfix else {
        return full();
    };
    match class_group(parsed.base.get(..postfix).unwrap_or(parsed.base)) {
        Some(POSTFIX_LOOKUP_GROUP) => full().or(Some(POSTFIX_LOOKUP_GROUP)),
        Some(group) => Some(group),
        // The slash was part of the value: `w-1/2`.
        None => full(),
    }
}

/// Sorts the runs between order-sensitive modifiers, so `hover:focus:` equals `focus:hover:`.
fn modifier_key(modifiers: &[&str]) -> String {
    let is_fixed =
        |modifier: &str| modifier.starts_with('[') || ORDER_SENSITIVE_MODIFIERS.contains(&modifier);
    let mut sorted = modifiers.to_vec();
    for run in sorted.split_mut(|modifier| is_fixed(modifier)) {
        run.sort_unstable();
    }
    sorted.join(":")
}

/// Removes the classes that a later class in the list overrides.
pub(super) fn merge(classes: &str) -> String {
    let mut taken: HashSet<(String, bool, Group<'_>)> = HashSet::new();
    let mut kept = Vec::new();
    for class in classes.split_whitespace().rev() {
        let parsed = parse_class(class);
        if let Some(group) = group_of(&parsed) {
            let modifiers = modifier_key(&parsed.modifiers);
            if !taken.insert((modifiers.clone(), parsed.is_important, group)) {
                continue;
            }
            if let Group::Utility(id) = group {
                taken.extend(conflicting_groups(id).iter().map(|conflict| {
                    (
                        modifiers.clone(),
                        parsed.is_important,
                        Group::Utility(conflict),
                    )
                }));
            }
        }
        kept.push(class);
    }
    kept.reverse();
    kept.join(" ")
}
