//! Checks the editor shows before saving.

use serde_json::Value;

use crate::criteria::{Criteria, Expr};
use crate::field::{Field, ValueType};
use crate::op::Op;
use crate::value;

/// One problem found by [`Criteria::validate`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    /// Where it is, such as `all[1].any[0]`, or `limitPercent`.
    pub path: String,
    /// What is wrong, in a sentence for the user.
    pub message: String,
}

impl std::fmt::Display for Issue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.path, self.message)
    }
}

impl Criteria {
    /// Lists problems with these criteria; empty when they are valid.
    ///
    /// Unknown operators and fields are not errors (they round-trip), but the
    /// local preview cannot run them, so they are reported too.
    pub fn validate(&self) -> Vec<Issue> {
        let mut issues = Vec::new();
        if !matches!(self.expr, Expr::All(_) | Expr::Any(_)) {
            push(
                &mut issues,
                "$",
                "the top level must be an \"all\" or \"any\" group",
            );
        }
        let root = match &self.expr {
            Expr::Any(_) => "any",
            _ => "all",
        };
        walk(&self.expr, root, &mut issues);
        if let Some(pct) = self.limit_percent
            && !(1..=100).contains(&pct)
        {
            push(&mut issues, "limitPercent", "must be between 1 and 100");
        }
        if self.limit_percent.is_some() && self.limit.is_some() {
            push(
                &mut issues,
                "limit",
                "limit and limitPercent are both set; limitPercent wins",
            );
        }
        if let Some(sort) = &self.sort
            && self.sort_keys().is_empty()
        {
            push(&mut issues, "sort", format!("\"{sort}\" names no field"));
        }
        issues
    }
}

fn push(issues: &mut Vec<Issue>, path: &str, message: impl Into<String>) {
    issues.push(Issue {
        path: path.to_owned(),
        message: message.into(),
    });
}

fn walk(expr: &Expr, path: &str, issues: &mut Vec<Issue>) {
    match expr {
        Expr::All(items) | Expr::Any(items) => {
            let key = if matches!(expr, Expr::All(_)) {
                "all"
            } else {
                "any"
            };
            if items.is_empty() {
                push(issues, path, format!("the \"{key}\" group has no rules"));
            }
            for (i, item) in items.iter().enumerate() {
                let child = match item {
                    Expr::All(_) => format!("{path}[{i}].all"),
                    Expr::Any(_) => format!("{path}[{i}].any"),
                    _ => format!("{path}[{i}]"),
                };
                walk(item, &child, issues);
            }
        }
        Expr::Rule { op, field, value } => check_rule(op, field, value, path, issues),
        Expr::Raw(_) => push(issues, path, "not a recognisable rule or group"),
    }
}

fn check_rule(op: &Op, field: &Field, val: &Value, path: &str, issues: &mut Vec<Issue>) {
    if let Op::Unknown(name) = op {
        push(issues, path, format!("unknown operator \"{name}\""));
        return;
    }
    // Custom tags are text.
    let value_type = field.resolve().map_or(ValueType::Text, |f| f.value_type());
    let mut bad = |msg: &str| push(issues, path, msg);
    match op {
        Op::InTheRange => match value::as_pair(val) {
            None => bad("inTheRange needs a list of two values"),
            Some((a, b)) => {
                let ok = |v: &Value| match value_type {
                    ValueType::Date => value::as_date(v).is_some(),
                    ValueType::Number | ValueType::Rating => value::as_number(v).is_some(),
                    _ => value::as_text(v).is_some(),
                };
                if !ok(a) || !ok(b) {
                    bad("inTheRange values do not match the field type");
                }
            }
        },
        Op::InTheLast | Op::NotInTheLast => {
            if value_type != ValueType::Date {
                bad("inTheLast and notInTheLast only apply to date fields");
            } else if !value::as_number(val).is_some_and(|n| n >= 0.0) {
                bad("expected a number of days");
            }
        }
        Op::Before | Op::After => {
            if value_type != ValueType::Date {
                bad("before and after only apply to date fields");
            } else if value::as_date(val).is_none() {
                bad("expected a date such as 2024-05-01");
            }
        }
        Op::InPlaylist | Op::NotInPlaylist => {
            if value_type != ValueType::Playlist {
                bad("playlist operators apply to the \"id\" field");
            } else if value::as_playlist_id(val).is_none() {
                bad("expected a playlist id");
            }
        }
        Op::IsMissing | Op::IsPresent => {
            if !val.is_null() && value::as_bool(val).is_none() {
                bad("expected true or false");
            }
        }
        _ => match value_type {
            ValueType::Playlist => bad("this field only works with inPlaylist and notInPlaylist"),
            ValueType::Number | ValueType::Rating if value::as_number(val).is_none() => {
                bad("expected a number");
            }
            ValueType::Boolean if value::as_bool(val).is_none() => bad("expected true or false"),
            ValueType::Date if value::as_date(val).is_none() => {
                bad("expected a date such as 2024-05-01");
            }
            ValueType::Text if value::as_text(val).is_none() => bad("expected text"),
            _ => {}
        },
    }
}
