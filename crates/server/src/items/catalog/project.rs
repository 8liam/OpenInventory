//! Cuts item data down to the fields the server reads.

use std::fmt;
use std::io;

use serde::de::{DeserializeSeed, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::ser::Serialize;
use serde_json::ser::Formatter;
use serde_json::{Map, Number, Value};

use super::config::{Field, Fields};

/// Reads any JSON, keeping only the fields in the shape; lists are looked through, and absent
/// fields stay absent. What is dropped is never held, and a full skins file is mostly dropped.
#[derive(Clone, Copy)]
struct Projection(Fields);

fn child(shape: Fields, key: &str) -> Option<Field> {
    shape
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, field)| *field)
}

impl<'de> DeserializeSeed<'de> for Projection {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Projection {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("any JSON value")
    }

    fn visit_bool<E>(self, value: bool) -> Result<Value, E> {
        Ok(Value::Bool(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Value, E> {
        Ok(Number::from_f64(value).map_or(Value::Null, Value::Number))
    }

    fn visit_str<E>(self, value: &str) -> Result<Value, E> {
        Ok(Value::from(value))
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<Value, A::Error> {
        let mut kept = Vec::new();
        while let Some(entry) = list.next_element_seed(self)? {
            kept.push(entry);
        }
        Ok(Value::Array(kept))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut record: A) -> Result<Value, A::Error> {
        let mut kept = Map::new();
        while let Some(key) = record.next_key::<String>()? {
            let value = match child(self.0, &key) {
                None => {
                    record.next_value::<IgnoredAny>()?;
                    continue;
                }
                Some(Field::Keep) => record.next_value()?,
                Some(Field::Nested(shape)) => record.next_value_seed(Projection(shape))?,
            };
            kept.insert(key, value);
        }
        Ok(Value::Object(kept))
    }
}

/// Reads `json` with only the fields in `shape`.
pub(super) fn project(json: &str, shape: Fields) -> serde_json::Result<Value> {
    let mut reader = serde_json::Deserializer::from_str(json);
    let value = Projection(shape).deserialize(&mut reader)?;
    reader.end()?;
    Ok(value)
}

/// Whether a cached record holds only whitelisted fields, so projecting its file can be skipped.
/// Nested lists are judged by their first entry, as a file is by its first record.
pub(super) fn is_slim(value: &Value, shape: Fields) -> bool {
    match value {
        Value::Array(list) => list.first().is_none_or(|entry| is_slim(entry, shape)),
        Value::Object(record) => record.iter().all(|(key, value)| match child(shape, key) {
            None => false,
            Some(Field::Keep) => true,
            Some(Field::Nested(shape)) => is_slim(value, shape),
        }),
        _ => true,
    }
}

/// The field list as the TypeScript server wrote it: `JSON.stringify` of the nested shape.
pub(super) fn signature(shape: Fields) -> String {
    fn to_value(shape: Fields) -> Value {
        let fields = shape.iter().map(|(name, field)| {
            let value = match field {
                Field::Keep => Value::Bool(true),
                Field::Nested(shape) => to_value(shape),
            };
            ((*name).to_owned(), value)
        });
        Value::Object(fields.collect())
    }
    to_value(shape).to_string()
}

struct AsciiFormatter;

impl Formatter for AsciiFormatter {
    fn write_string_fragment<W: io::Write + ?Sized>(
        &mut self,
        writer: &mut W,
        fragment: &str,
    ) -> io::Result<()> {
        let mut rest = fragment;
        while let Some(start) = rest.find(|character: char| !character.is_ascii()) {
            let (ascii, tail) = rest.split_at(start);
            writer.write_all(ascii.as_bytes())?;
            let mut characters = tail.chars();
            if let Some(character) = characters.next() {
                for unit in character.encode_utf16(&mut [0; 2]) {
                    write!(writer, "\\u{unit:04x}")?;
                }
            }
            rest = characters.as_str();
        }
        writer.write_all(rest.as_bytes())
    }
}

/// JSON with every non-ASCII character escaped. The TypeScript server reads such a row much
/// faster, and may be given this database back.
pub(super) fn to_ascii_json(value: &Value) -> serde_json::Result<Vec<u8>> {
    let mut json = Vec::new();
    value.serialize(&mut serde_json::Serializer::with_formatter(
        &mut json,
        AsciiFormatter,
    ))?;
    Ok(json)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::config::FIELDS;
    use super::*;

    #[test]
    fn slimness_is_judged_through_nested_records_and_lists() {
        for (record, slim) in [
            (json!({"name": "a", "rarity": null, "contains": []}), true),
            (json!({"name": "a", "description": "long"}), false),
            (json!({"rarity": {"id": "r", "extra": 1}}), false),
            (json!({"contains": [{"id": "x", "name": "unread"}]}), false),
        ] {
            assert_eq!(is_slim(&record, FIELDS), slim, "{record}");
        }
    }

    #[test]
    fn only_whitelisted_fields_survive_in_their_order() {
        let full = r##"[{"name":"★ 😀","description":{"a":[1]},"rarity":{"color":"#1","x":1,"id":"r"},"min_float":0.06,"wear":null,"contains":[{"name":"n","id":"i"}]}]"##;
        let kept = project(full, FIELDS).unwrap();
        assert_eq!(
            String::from_utf8(to_ascii_json(&kept).unwrap()).unwrap(),
            r##"[{"name":"\u2605 \ud83d\ude00","rarity":{"color":"#1","id":"r"},"min_float":0.06,"wear":null,"contains":[{"id":"i"}]}]"##
        );
        assert!(project("[] trailing", FIELDS).is_err());
    }
}
