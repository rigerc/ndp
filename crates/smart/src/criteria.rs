//! The smart playlist rule model and its Navidrome-compatible JSON.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::field::Field;
use crate::op::Op;

/// Sort direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Order {
    /// Ascending (`"asc"`).
    Asc,
    /// Descending (`"desc"`).
    Desc,
}

impl Order {
    /// The JSON spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Order::Asc => "asc",
            Order::Desc => "desc",
        }
    }
}

/// One entry of a parsed `sort` string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SortKey {
    /// The field name as written, without any `+` or `-` prefix. May be
    /// `random`.
    pub field: String,
    /// Whether this key sorts descending after combining its prefix with
    /// the criteria's `order`.
    pub descending: bool,
}

/// A node of the rule tree.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// Every child must match (`{"all": [...]}`).
    All(Vec<Expr>),
    /// At least one child must match (`{"any": [...]}`).
    Any(Vec<Expr>),
    /// A single comparison (`{"<op>": {"<field>": <value>}}`).
    Rule {
        /// The operator.
        op: Op,
        /// The field it applies to.
        field: Field,
        /// The comparison value, raw JSON.
        value: Value,
    },
    /// JSON that is not a recognisable group or rule (for example a rule with
    /// two fields). Kept verbatim and written back unchanged; it cannot be
    /// compiled.
    Raw(Value),
}

/// Why JSON could not be read as [`Criteria`].
#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    /// The text is not valid JSON.
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    /// The top level is not a JSON object.
    #[error("criteria must be a JSON object")]
    NotAnObject,
    /// Neither `all` nor `any` is present.
    #[error("criteria need a top-level \"all\" or \"any\" list")]
    MissingGroup,
    /// Both `all` and `any` are present.
    #[error("criteria cannot have both \"all\" and \"any\" at the top level")]
    BothGroups,
    /// A known key holds a value of the wrong shape.
    #[error("invalid value for \"{key}\": {reason}")]
    InvalidKey {
        /// The offending key.
        key: &'static str,
        /// What was wrong.
        reason: &'static str,
    },
}

/// A complete smart playlist definition, as in a Navidrome `.nsp` file.
///
/// Serializes to and from Navidrome's JSON: a top-level `all` or `any` list
/// plus optional `sort`, `order`, `limit` and `limitPercent`. Any other
/// top-level key (`name`, `comment`, `public`, ...) is kept in
/// [`Criteria::extra`] and written back.
#[derive(Debug, Clone, PartialEq)]
pub struct Criteria {
    /// The top-level group: [`Expr::All`] or [`Expr::Any`].
    pub expr: Expr,
    /// Sort keys: a field name, `random`, or a comma list with `+`/`-`
    /// prefixes such as `-year,title`.
    pub sort: Option<String>,
    /// Direction; flips every key when [`Order::Desc`].
    pub order: Option<Order>,
    /// Maximum number of songs.
    pub limit: Option<u32>,
    /// Maximum number of songs as a percentage (1 to 100) of the matches.
    pub limit_percent: Option<u8>,
    /// Other top-level keys, preserved verbatim.
    pub extra: Map<String, Value>,
}

impl Expr {
    /// Reads one node. Never fails: unrecognised shapes become [`Expr::Raw`].
    pub fn from_value(value: Value) -> Expr {
        if let Value::Object(map) = &value
            && map.len() == 1
            && let Some((key, body)) = map.iter().next()
        {
            match (key.as_str(), body) {
                ("all", Value::Array(items)) => {
                    return Expr::All(items.iter().cloned().map(Expr::from_value).collect());
                }
                ("any", Value::Array(items)) => {
                    return Expr::Any(items.iter().cloned().map(Expr::from_value).collect());
                }
                ("all" | "any", _) => {}
                (op, Value::Object(fields)) if fields.len() == 1 => {
                    if let Some((field, val)) = fields.iter().next() {
                        return Expr::Rule {
                            op: Op::from_name(op),
                            field: Field::from_name(field),
                            value: val.clone(),
                        };
                    }
                }
                _ => {}
            }
        }
        Expr::Raw(value)
    }

    /// Writes this node as Navidrome JSON.
    pub fn to_value(&self) -> Value {
        match self {
            Expr::All(items) => single("all", items.iter().map(Expr::to_value).collect()),
            Expr::Any(items) => single("any", items.iter().map(Expr::to_value).collect()),
            Expr::Rule { op, field, value } => {
                let mut inner = Map::new();
                inner.insert(field.name().to_owned(), value.clone());
                let mut outer = Map::new();
                outer.insert(op.as_str().to_owned(), Value::Object(inner));
                Value::Object(outer)
            }
            Expr::Raw(value) => value.clone(),
        }
    }
}

fn single(key: &str, items: Vec<Value>) -> Value {
    let mut map = Map::new();
    map.insert(key.to_owned(), Value::Array(items));
    Value::Object(map)
}

fn items(value: Value, key: &'static str) -> Result<Vec<Expr>, ParseError> {
    match value {
        Value::Array(list) => Ok(list.into_iter().map(Expr::from_value).collect()),
        _ => Err(ParseError::InvalidKey {
            key,
            reason: "expected a list",
        }),
    }
}

fn take_uint(map: &mut Map<String, Value>, key: &'static str) -> Result<Option<u64>, ParseError> {
    match map.remove(key) {
        None => Ok(None),
        Some(Value::Number(n)) => n.as_u64().map(Some).ok_or(ParseError::InvalidKey {
            key,
            reason: "expected a non-negative integer",
        }),
        Some(_) => Err(ParseError::InvalidKey {
            key,
            reason: "expected a number",
        }),
    }
}

impl Criteria {
    /// Creates criteria with no sort or limit.
    pub fn new(expr: Expr) -> Criteria {
        Criteria {
            expr,
            sort: None,
            order: None,
            limit: None,
            limit_percent: None,
            extra: Map::new(),
        }
    }

    /// Parses `.nsp` / API JSON text.
    pub fn from_json(text: &str) -> Result<Criteria, ParseError> {
        Criteria::from_value(serde_json::from_str(text)?)
    }

    /// Reads criteria from a JSON value.
    ///
    /// `order` is accepted in any ASCII case and written back lower case.
    pub fn from_value(value: Value) -> Result<Criteria, ParseError> {
        let Value::Object(mut map) = value else {
            return Err(ParseError::NotAnObject);
        };
        let expr = match (map.remove("all"), map.remove("any")) {
            (Some(list), None) => Expr::All(items(list, "all")?),
            (None, Some(list)) => Expr::Any(items(list, "any")?),
            (None, None) => return Err(ParseError::MissingGroup),
            (Some(_), Some(_)) => return Err(ParseError::BothGroups),
        };
        let sort = match map.remove("sort") {
            None => None,
            Some(Value::String(s)) => Some(s),
            Some(_) => {
                return Err(ParseError::InvalidKey {
                    key: "sort",
                    reason: "expected a string",
                });
            }
        };
        let order = match map.remove("order") {
            None => None,
            Some(Value::String(s)) if s.eq_ignore_ascii_case("asc") => Some(Order::Asc),
            Some(Value::String(s)) if s.eq_ignore_ascii_case("desc") => Some(Order::Desc),
            Some(_) => {
                return Err(ParseError::InvalidKey {
                    key: "order",
                    reason: "expected \"asc\" or \"desc\"",
                });
            }
        };
        let limit = take_uint(&mut map, "limit")?
            .map(|n| {
                u32::try_from(n).map_err(|_| ParseError::InvalidKey {
                    key: "limit",
                    reason: "too large",
                })
            })
            .transpose()?;
        let limit_percent = take_uint(&mut map, "limitPercent")?
            .map(|n| {
                u8::try_from(n).map_err(|_| ParseError::InvalidKey {
                    key: "limitPercent",
                    reason: "too large",
                })
            })
            .transpose()?;
        Ok(Criteria {
            expr,
            sort,
            order,
            limit,
            limit_percent,
            extra: map,
        })
    }

    /// Writes the criteria as Navidrome JSON, extra keys included.
    pub fn to_value(&self) -> Value {
        let mut map = self.extra.clone();
        match &self.expr {
            Expr::All(list) => {
                map.insert("all".into(), list.iter().map(Expr::to_value).collect());
            }
            Expr::Any(list) => {
                map.insert("any".into(), list.iter().map(Expr::to_value).collect());
            }
            // Not a group: store it as the only member of an `all` list so
            // the output stays valid criteria.
            other => {
                map.insert("all".into(), Value::Array(vec![other.to_value()]));
            }
        }
        if let Some(sort) = &self.sort {
            map.insert("sort".into(), Value::String(sort.clone()));
        }
        if let Some(order) = self.order {
            map.insert("order".into(), Value::String(order.as_str().to_owned()));
        }
        if let Some(limit) = self.limit {
            map.insert("limit".into(), Value::from(limit));
        }
        if let Some(percent) = self.limit_percent {
            map.insert("limitPercent".into(), Value::from(percent));
        }
        Value::Object(map)
    }

    /// Writes the criteria as pretty-printed JSON text.
    pub fn to_json_pretty(&self) -> String {
        // Writing a `Value` to a string cannot fail.
        serde_json::to_string_pretty(&self.to_value()).unwrap_or_default()
    }

    /// Parses [`Criteria::sort`] into keys.
    ///
    /// Each comma-separated entry may start with `+` (ascending) or `-`
    /// (descending). Assumption, following Navidrome: when `order` is `desc`
    /// every key is flipped, so `-year` with `order: desc` sorts ascending.
    pub fn sort_keys(&self) -> Vec<SortKey> {
        let flip = self.order == Some(Order::Desc);
        let Some(sort) = &self.sort else {
            return Vec::new();
        };
        sort.split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|entry| {
                let (field, minus) = if let Some(rest) = entry.strip_prefix('-') {
                    (rest, true)
                } else {
                    (entry.strip_prefix('+').unwrap_or(entry), false)
                };
                SortKey {
                    field: field.trim().to_owned(),
                    descending: minus != flip,
                }
            })
            .collect()
    }
}

impl Serialize for Criteria {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.to_value().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Criteria {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        Criteria::from_value(value).map_err(serde::de::Error::custom)
    }
}

impl Serialize for Expr {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.to_value().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Expr {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(Expr::from_value(Value::deserialize(deserializer)?))
    }
}
