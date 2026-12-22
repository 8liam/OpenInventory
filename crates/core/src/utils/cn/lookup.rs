//! Finds the group a utility class belongs to.

use std::collections::HashMap;
use std::sync::OnceLock;

use super::checks::Check;
use super::rules::{self, BARE, Groups, Rule};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Group<'a> {
    Utility(&'static str),
    /// `[property:value]` conflicts only with the same property.
    ArbitraryProperty(&'a str),
}

#[derive(Default)]
struct Lookup {
    exact: HashMap<String, &'static str>,
    /// Checks for what follows a prefix, in rule order.
    checks: HashMap<&'static str, Vec<(Check, &'static str)>>,
}

impl Lookup {
    fn add(&mut self, group: &'static str, prefix: &'static str, rule: &Rule) {
        for word in rule.words.split_whitespace() {
            let class = match (prefix, word) {
                (prefix, BARE) => prefix.to_owned(),
                ("", word) => word.to_owned(),
                (prefix, word) => format!("{prefix}-{word}"),
            };
            self.exact.insert(class, group);
        }
        if !rule.checks.is_empty() {
            let checks = self.checks.entry(prefix).or_default();
            checks.extend(rule.checks.iter().map(|check| (*check, group)));
        }
    }

    fn build() -> Self {
        let mut lookup = Self::default();
        for rule in rules::all() {
            match rule.groups {
                Groups::One { id, prefix } => lookup.add(id, prefix, rule),
                Groups::NamedByPrefix(ids) => {
                    for id in ids.split_whitespace() {
                        lookup.add(id, id, rule);
                    }
                }
            }
        }
        lookup
    }

    fn check(&self, prefix: &str, rest: &str) -> Option<&'static str> {
        let checks = self.checks.get(prefix)?;
        checks
            .iter()
            .find(|(check, _)| check.matches(rest))
            .map(|(_, group)| *group)
    }

    /// An exact class wins, then the longest prefix with a check that passes.
    fn find(&self, class: &str) -> Option<&'static str> {
        let exact = self.exact.get(class).copied();
        exact
            .or_else(|| {
                class
                    .rmatch_indices('-')
                    .find_map(|(dash, _)| self.check(&class[..dash], &class[dash + 1..]))
            })
            .or_else(|| self.check("", class))
    }
}

fn lookup() -> &'static Lookup {
    static LOOKUP: OnceLock<Lookup> = OnceLock::new();
    LOOKUP.get_or_init(Lookup::build)
}

/// The group of a class without modifiers. `None` for classes Tailwind does not define.
pub(super) fn class_group(class: &str) -> Option<Group<'_>> {
    if let Some(content) = class
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        let (property, _) = content.split_once(':')?;
        return (!property.is_empty()).then_some(Group::ArbitraryProperty(property));
    }
    // A negative utility shares the group of the positive one.
    let positive = class.strip_prefix('-').unwrap_or(class);
    lookup().find(positive).map(Group::Utility)
}
