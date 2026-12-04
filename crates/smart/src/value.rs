//! Interpreting raw rule values by field type.

use serde_json::Value;

/// A number from JSON, accepting numeric strings.
pub(crate) fn as_number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse().ok().filter(|n: &f64| n.is_finite()),
        _ => None,
    }
}

/// Text from JSON; numbers are written out.
pub(crate) fn as_text(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// A boolean from JSON, accepting `0`/`1` and `"true"`/`"false"`.
pub(crate) fn as_bool(value: &Value) -> Option<bool> {
    match value {
        Value::Bool(b) => Some(*b),
        Value::Number(n) => match n.as_i64() {
            Some(0) => Some(false),
            Some(1) => Some(true),
            _ => None,
        },
        Value::String(s) if s.eq_ignore_ascii_case("true") => Some(true),
        Value::String(s) if s.eq_ignore_ascii_case("false") => Some(false),
        _ => None,
    }
}

/// A date as `YYYY`, `YYYY-MM`, `YYYY-MM-DD`, or either of the last followed
/// by a `T` time part.
pub(crate) fn as_date(value: &Value) -> Option<String> {
    let text = as_text(value)?;
    let text = text.trim();
    let date_part = text.split('T').next().unwrap_or(text);
    let mut parts = date_part.split('-');
    let ok = |p: Option<&str>, len: usize| {
        p.is_some_and(|p| p.len() == len && p.bytes().all(|b| b.is_ascii_digit()))
    };
    let year = ok(parts.next(), 4);
    let rest: Vec<&str> = parts.collect();
    let rest_ok = match rest.as_slice() {
        [] => true,
        [m] => ok(Some(m), 2),
        [m, d] => ok(Some(m), 2) && ok(Some(d), 2),
        _ => false,
    };
    (year && rest_ok).then(|| text.to_owned())
}

/// The `[low, high]` pair of an `inTheRange` value.
pub(crate) fn as_pair(value: &Value) -> Option<(&Value, &Value)> {
    match value {
        Value::Array(items) => match items.as_slice() {
            [a, b] => Some((a, b)),
            _ => None,
        },
        _ => None,
    }
}

/// The playlist id of an `inPlaylist` value: a string or `{"id": "..."}`.
pub(crate) fn as_playlist_id(value: &Value) -> Option<String> {
    match value {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Object(map) => match map.get("id") {
            Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
            _ => None,
        },
        _ => None,
    }
}
