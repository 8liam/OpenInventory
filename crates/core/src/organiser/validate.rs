//! The rules saved in the browser and the plan request, checked as the zod schemas did.

use std::fmt::Display;

use serde_json::{Map, Value};

use super::config::{MAX_CONDITIONS_PER_RULE, MAX_PLAN_STEPS, MAX_RULES, MAX_VALUE_LENGTH};
use super::types::{ConditionKind, OrganiserRule, PlanRequest, PlanRequestStep, RuleCondition};
use crate::utils::js_text::js_trim;

/// The first value that breaks the rules. `path` is dotted (`0.conditions.1.value`).
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Invalid input")]
pub struct InvalidInput {
    pub path: String,
}

type Checked<T> = Result<T, InvalidInput>;

fn invalid<T>(path: impl Display) -> Checked<T> {
    Err(InvalidInput {
        path: path.to_string(),
    })
}

fn object(value: Value, path: &str) -> Checked<Map<String, Value>> {
    match value {
        Value::Object(fields) => Ok(fields),
        _ => invalid(path),
    }
}

/// A non-empty string of at most `MAX_VALUE_LENGTH` code points.
fn text(value: Option<Value>, path: impl Display, clean: fn(&str) -> &str) -> Checked<String> {
    let Some(Value::String(raw)) = value else {
        return invalid(path);
    };
    let text = clean(&raw);
    if (1..=MAX_VALUE_LENGTH).contains(&text.chars().count()) {
        Ok(text.to_owned())
    } else {
        invalid(path)
    }
}

fn id(fields: &mut Map<String, Value>, name: &str, path: &str) -> Checked<String> {
    text(fields.remove(name), format_args!("{path}.{name}"), |id| id)
}

/// Reads every entry of an array whose length is within `length`.
fn list<T>(
    value: Option<Value>,
    path: &str,
    length: std::ops::RangeInclusive<usize>,
    read: fn(Value, &str) -> Checked<T>,
) -> Checked<Vec<T>> {
    let Some(Value::Array(entries)) = value else {
        return invalid(path);
    };
    let within = length.contains(&entries.len());
    let prefix = if path.is_empty() {
        String::new()
    } else {
        format!("{path}.")
    };
    let read = entries
        .into_iter()
        .enumerate()
        .map(|(at, entry)| read(entry, &format!("{prefix}{at}")))
        .collect::<Checked<Vec<T>>>()?;
    if within { Ok(read) } else { invalid(path) }
}

fn condition(value: Value, path: &str) -> Checked<RuleCondition> {
    let mut fields = object(value, path)?;
    let kind = fields
        .get("kind")
        .and_then(Value::as_str)
        .and_then(ConditionKind::parse);
    let Some(kind) = kind else {
        return invalid(format_args!("{path}.kind"));
    };
    let value = text(
        fields.remove("value"),
        format_args!("{path}.value"),
        js_trim,
    )?;
    Ok(RuleCondition { kind, value })
}

fn rule(value: Value, path: &str) -> Checked<OrganiserRule> {
    let mut fields = object(value, path)?;
    Ok(OrganiserRule {
        id: id(&mut fields, "id", path)?,
        target_unit_id: id(&mut fields, "targetUnitId", path)?,
        conditions: list(
            fields.remove("conditions"),
            &format!("{path}.conditions"),
            1..=MAX_CONDITIONS_PER_RULE,
            condition,
        )?,
    })
}

/// Reads a saved rule list. Condition values come back trimmed.
pub fn parse_rules(value: Value) -> Checked<Vec<OrganiserRule>> {
    list(Some(value), "", 0..=MAX_RULES, rule)
}

fn step(value: Value, path: &str) -> Checked<PlanRequestStep> {
    let mut fields = object(value, path)?;
    Ok(PlanRequestStep {
        from: id(&mut fields, "from", path)?,
        to: id(&mut fields, "to", path)?,
        item_ids: list(
            fields.remove("itemIds"),
            &format!("{path}.itemIds"),
            1..=usize::MAX,
            |id, path| text(Some(id), path, |id| id),
        )?,
    })
}

/// Reads the body of the plan-execution request.
pub fn parse_plan_request(body: Value) -> Checked<PlanRequest> {
    let steps = object(body, "")?.remove("steps");
    list(steps, "steps", 1..=MAX_PLAN_STEPS, step).map(|steps| PlanRequest { steps })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn accepts_a_well_formed_rule_list_and_rejects_bad_conditions() {
        let with = |conditions: Value| json!([{ "id": "r", "targetUnitId": "u", "conditions": conditions }]);
        assert!(parse_rules(with(json!([{ "kind": "category", "value": "Container" }]))).is_ok());
        for bad in [
            json!([]),
            json!([{ "kind": "colour", "value": "red" }]),
            json!([{ "kind": "category", "value": "   " }]),
        ] {
            assert!(parse_rules(with(bad)).is_err());
        }
    }

    #[test]
    fn validates_plan_requests() {
        let step = json!({ "from": "1", "to": "2", "itemIds": ["3"] });
        let parsed = parse_plan_request(json!({ "accountId": "7", "steps": [step] })).unwrap();
        assert_eq!(parsed.steps[0].item_ids, ["3"]);
        let path = |body| parse_plan_request(body).unwrap_err().path;
        assert_eq!(path(json!({ "steps": [] })), "steps");
        assert_eq!(path(json!({})), "steps");
        let empty = json!({ "steps": [{ "from": "1", "to": "2", "itemIds": [] }] });
        assert_eq!(path(empty), "steps.0.itemIds");
        let number = json!({ "steps": [{ "from": "1", "to": 2, "itemIds": ["3"] }] });
        assert_eq!(path(number), "steps.0.to");
        let many = vec![json!({ "from": "1", "to": "2", "itemIds": ["3"] }); MAX_PLAN_STEPS + 1];
        assert_eq!(path(json!({ "steps": many })), "steps");
    }
}
