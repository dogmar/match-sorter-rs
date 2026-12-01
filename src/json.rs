//! Items as [`serde_json::Value`], with upstream's string keys: property names
//! and dotted paths such as `"name.first"` or `"aliases.*.name"`.
//!
//! ```
//! use match_sorter::{Key, Options, match_sorter};
//! use serde_json::json;
//!
//! let people = [json!({"name": {"first": "baz"}}), json!({"name": {"first": "bat"}})];
//! let options = Options::default().keys([Key::path("name.first")]);
//! assert_eq!(match_sorter(&people, "ba", &options), [&people[1], &people[0]]);
//! ```

use std::borrow::Cow;

use serde_json::Value;

use crate::{Key, KeyValues, MatchStr};

impl Key<'_, Value> {
    /// A key that reads a property, or a dotted path of them, the way
    /// upstream's string keys do. A `*` segment steps into every element of
    /// an array, and an array at the end of the path gives all its elements.
    pub fn path(path: &str) -> Self {
        let path = path.to_owned();
        Key::new(move |item: &Value| item_values(item, &path))
    }
}

impl MatchStr for Value {
    fn match_str(&self) -> Cow<'_, str> {
        match self {
            Value::String(s) => Cow::Borrowed(s),
            other => Cow::Owned(to_js_string(other)),
        }
    }
}

/// A getter's result as upstream reads it: `null` is no values, an array is
/// one value per element, anything else is one value.
impl KeyValues for Value {
    fn into_key_values(self) -> Vec<String> {
        match self {
            Value::Null => Vec::new(),
            Value::Array(values) => values.iter().map(to_js_string).collect(),
            other => vec![to_js_string(&other)],
        }
    }
}

/// JavaScript's `String(value)`.
pub fn to_js_string(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => match n.as_i64() {
            Some(i) if i.unsigned_abs() < 1 << 53 => i.to_string(),
            _ => js_number(n.as_f64().unwrap_or(f64::NAN)),
        },
        Value::String(s) => s.clone(),
        Value::Array(values) => values
            .iter()
            .map(|v| {
                if v.is_null() {
                    String::new()
                } else {
                    to_js_string(v)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_owned(),
    }
}

/// JavaScript's `Number.prototype.toString()` for a finite number.
fn js_number(n: f64) -> String {
    let magnitude = n.abs();
    if n == 0.0 {
        "0".to_owned()
    } else if (1e-6..1e21).contains(&magnitude) {
        format!("{n}")
    } else {
        // Rust writes `1e21` and `1e-7`; JavaScript writes `1e+21` and `1e-7`.
        let s = format!("{n:e}");
        match s.split_once('e') {
            Some((mantissa, exp)) if !exp.starts_with('-') => format!("{mantissa}e+{exp}"),
            _ => s,
        }
    }
}

/// `getItemValues` for a string key.
fn item_values(item: &Value, key: &str) -> Vec<String> {
    if item.is_null() {
        return Vec::new();
    }
    match own_property(item, key) {
        Some(value) => value.into_key_values(),
        None if key.contains('.') => nested_values(item, key).iter().map(to_js_string).collect(),
        None => Vec::new(),
    }
}

/// `getNestedValues`: follows a dotted path through every value along the way.
fn nested_values(item: &Value, path: &str) -> Vec<Value> {
    let mut values = vec![item.clone()];
    for key in path.split('.') {
        let mut next = Vec::new();
        for value in values.iter().filter(|v| !v.is_null()) {
            match own_property(value, key) {
                Some(Value::Null) => {}
                Some(found) => next.push(found),
                None if key == "*" => concat(&mut next, value.clone()),
                None => {}
            }
        }
        values = next;
    }
    if values.first().is_some_and(Value::is_array) {
        let mut flat = Vec::new();
        for value in values {
            concat(&mut flat, value);
        }
        return flat;
    }
    values
}

/// JavaScript's `array.concat(value)`: spreads an array, appends anything else.
fn concat(into: &mut Vec<Value>, value: Value) {
    match value {
        Value::Array(values) => into.extend(values),
        other => into.push(other),
    }
}

/// `Object.hasOwnProperty.call(value, key) ? value[key] : undefined`.
fn own_property(value: &Value, key: &str) -> Option<Value> {
    match value {
        Value::Object(map) => map.get(key).cloned(),
        Value::Array(values) if key == "length" => Some(values.len().into()),
        Value::Array(values) => array_index(key).and_then(|i| values.get(i)).cloned(),
        Value::String(s) if key == "length" => Some(s.encode_utf16().count().into()),
        Value::String(s) => {
            let unit = *s.encode_utf16().collect::<Vec<_>>().get(array_index(key)?)?;
            Some(Value::String(String::from_utf16_lossy(&[unit])))
        }
        _ => None,
    }
}

/// `key` as an array index, if JavaScript would treat it as one.
fn array_index(key: &str) -> Option<usize> {
    let index: u32 = key.parse().ok()?;
    (index.to_string() == key && index != u32::MAX).then_some(index as usize)
}
