use serde::Deserialize;

use super::ClassValue;
use super::lookup::{Group, class_group};
use super::merge::merge;
use crate::cn;
use crate::test_support::load_golden;

/// Indexes into `classes`, and the merged text when it is not simply the inputs joined.
type Row = (Vec<usize>, Option<String>);
/// A class, and which of the probes it removes when it follows them.
type Removals = Vec<(String, Vec<usize>)>;

#[derive(Deserialize)]
#[serde(untagged)]
enum Input {
    Text(String),
    /// `false`, which clsx skips. Null reads as `None` one level up.
    Flag(bool),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CnGolden {
    classes: Vec<String>,
    single: Vec<Row>,
    pairs: Vec<Row>,
    triples: Vec<Row>,
    special: Vec<(Vec<Option<Input>>, String)>,
    app_tokens: Vec<String>,
    app_removals: Removals,
    probes: Vec<String>,
    probe_removals: Removals,
    samples: Vec<(String, Option<String>)>,
}

fn check_rows(classes: &[String], rows: &[Row]) {
    assert!(!rows.is_empty());
    for (indexes, expected) in rows {
        let input = indexes
            .iter()
            .map(|index| classes[*index].as_str())
            .collect::<Vec<_>>();
        let input = input
            .join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(
            merge(&input),
            *expected.as_ref().unwrap_or(&input),
            "{input}"
        );
    }
}

fn check_removals(probes: &[String], removals: &Removals) {
    assert!(!removals.is_empty());
    for (last, expected) in removals {
        let removes = |probe: &str| merge(&format!("{probe} {last}")) == *last;
        let removed: Vec<usize> = (0..probes.len())
            .filter(|index| removes(&probes[*index]))
            .collect();
        assert_eq!(&removed, expected, "{last}");
    }
}

#[test]
fn the_classes_components_pass_merge_like_tailwind_merge() {
    let golden: CnGolden = load_golden("cn");
    check_rows(&golden.classes, &golden.single);
    check_rows(&golden.classes, &golden.pairs);
    check_rows(&golden.classes, &golden.triples);
}

#[test]
fn every_class_in_the_app_removes_the_same_classes() {
    let golden: CnGolden = load_golden("cn");
    check_removals(&golden.app_tokens, &golden.app_removals);
}

#[test]
fn every_class_group_removes_the_same_groups() {
    let golden: CnGolden = load_golden("cn");
    check_removals(&golden.probes, &golden.probe_removals);
}

#[test]
fn sample_classes_land_in_the_same_group() {
    let golden: CnGolden = load_golden("cn");
    assert!(!golden.samples.is_empty());
    for (class, expected) in &golden.samples {
        let group = class_group(class).map(|group| match group {
            Group::Utility(id) => id.to_owned(),
            Group::ArbitraryProperty(property) => format!("arbitrary..{property}"),
        });
        assert_eq!(&group, expected, "{class}");
    }
}

#[test]
fn modifiers_marks_and_postfixes_match() {
    let golden: CnGolden = load_golden("cn");
    for (inputs, expected) in &golden.special {
        let values: Vec<Option<&str>> = inputs
            .iter()
            .map(|input| match input {
                Some(Input::Text(text)) => Some(text.as_str()),
                Some(Input::Flag(flag)) => {
                    assert!(!flag);
                    None
                }
                None => None,
            })
            .collect();
        let values: Vec<&dyn ClassValue> = values
            .iter()
            .map(|value| value as &dyn ClassValue)
            .collect();
        assert_eq!(&super::cn(&values), expected, "{expected}");
    }
}

#[test]
fn the_macro_takes_text_and_conditions() {
    let override_class: Option<String> = Some("text-accent-ink".to_owned());
    let classes = cn!(
        "p-2 text-xs",
        true.then_some("p-4"),
        false.then_some("p-6"),
        override_class
    );
    assert_eq!(classes, "text-xs p-4 text-accent-ink");
    assert_eq!(cn!(), "");
}
