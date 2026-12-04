//! Compiles [`Criteria`] to parameterised SQLite over the local library.
//!
//! The query reads the `smart_songs` view (aliased `s`) and the `song_tags`,
//! `playlists` and `playlist_songs` tables, as described in the library
//! crate's `SCHEMA.md`. Values are never interpolated: every comparison value
//! is a bound parameter, in the order its `?` appears in the SQL.
//!
//! Semantics worth knowing:
//!
//! - Text comparisons are case-insensitive (`COLLATE NOCASE`, `LIKE`).
//! - Date fields compare by prefix: a rule value of `2024-05` matches every
//!   timestamp in May 2024, `before`/`after` compare the same prefix, and
//!   `inTheRange` includes both ends. `inTheLast N` means within the last N
//!   x 24 hours before [`CompileOptions::now`].
//! - `notInTheLast`, `isNot` and `notContains` also match songs where the
//!   field is NULL (for example a song that was never played).
//! - Multi-valued fields (`genre`, `mood`, custom tags) match through
//!   `song_tags`: a positive rule needs one matching value, a negative rule
//!   (`isNot`, `notContains`) needs none.
//! - `limitPercent` takes precedence over `limit` and is rounded down, but is
//!   at least one song whenever anything matches. A `limit` or
//!   `limitPercent` of zero means unset, as in Navidrome.
//! - With `count_only`, the query returns one row with the number of songs
//!   the playlist would hold, so limits are applied; sorting is skipped.
//! - With no `sort`, rows are ordered by `s.id` so results are stable.

use jiff::{SignedDuration, Timestamp};
use serde_json::Value;

use crate::criteria::{Criteria, Expr};
use crate::field::{Field, Source, ValueType};
use crate::op::Op;
use crate::value;

/// A bound SQL parameter.
#[derive(Debug, Clone, PartialEq)]
pub enum SqlValue {
    /// SQL NULL.
    Null,
    /// A 64-bit integer.
    Integer(i64),
    /// A 64-bit float.
    Real(f64),
    /// UTF-8 text.
    Text(String),
}

/// A query ready to run: select `id` (or a single count) with these params.
#[derive(Debug, Clone, PartialEq)]
pub struct CompiledQuery {
    /// SQL with positional `?` placeholders.
    pub sql: String,
    /// Parameters in placeholder order.
    pub params: Vec<SqlValue>,
}

/// Inputs that vary per run.
#[derive(Debug, Clone, Default)]
pub struct CompileOptions {
    /// The current time, for `inTheLast` and `notInTheLast`. Passed in so
    /// results are deterministic.
    pub now: Timestamp,
    /// Restrict to these libraries. `Some(vec![])` matches nothing.
    pub library_ids: Option<Vec<i64>>,
    /// Return `SELECT count(*)` instead of the song ids.
    pub count_only: bool,
    /// An extra cap on the rows returned, such as a preview's 50.
    pub page_limit: Option<u32>,
}

impl CompileOptions {
    /// Options with the given clock and everything else off.
    pub fn new(now: Timestamp) -> Self {
        CompileOptions {
            now,
            ..Default::default()
        }
    }
}

/// The criteria use something that cannot be evaluated locally.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("cannot evaluate locally: {reason}")]
pub struct Unsupported {
    /// What is not supported.
    pub reason: String,
}

fn unsupported<T>(reason: impl Into<String>) -> Result<T, Unsupported> {
    Err(Unsupported {
        reason: reason.into(),
    })
}

struct Frag {
    sql: String,
    params: Vec<SqlValue>,
}

impl Frag {
    fn new(sql: impl Into<String>, params: Vec<SqlValue>) -> Frag {
        Frag {
            sql: sql.into(),
            params,
        }
    }
}

enum Loc {
    Column { col: &'static str, zero: bool },
    Tag(String),
}

fn locate(field: &Field) -> Result<(ValueType, Loc), Unsupported> {
    match field.resolve() {
        Some(known) => {
            let info = known.info();
            let loc = match info.source {
                Source::Column(col) => Loc::Column { col, zero: false },
                Source::ZeroColumn(col) => Loc::Column { col, zero: true },
                Source::Tag(name) => Loc::Tag(name.to_owned()),
                Source::Unsupported => {
                    return unsupported(format!("field \"{}\" has no local data", info.name));
                }
            };
            Ok((info.value_type, loc))
        }
        // A custom tag; song_tags names are lower case.
        None => Ok((ValueType::Text, Loc::Tag(field.name().to_lowercase()))),
    }
}

fn col_expr(col: &str, zero: bool) -> String {
    if zero {
        format!("COALESCE(s.{col}, 0)")
    } else {
        format!("s.{col}")
    }
}

fn number_param(n: f64) -> SqlValue {
    if n.fract() == 0.0 && n.abs() < 9.0e15 {
        SqlValue::Integer(n as i64)
    } else {
        SqlValue::Real(n)
    }
}

fn like_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '\\' | '%' | '_') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn text_of(value: &Value, field: &str) -> Result<String, Unsupported> {
    match value::as_text(value) {
        Some(t) => Ok(t),
        None => unsupported(format!("field \"{field}\" needs a text value")),
    }
}

fn number_of(value: &Value, field: &str) -> Result<f64, Unsupported> {
    match value::as_number(value) {
        Some(n) => Ok(n),
        None => unsupported(format!("field \"{field}\" needs a number")),
    }
}

fn date_of(value: &Value, field: &str) -> Result<String, Unsupported> {
    match value::as_date(value) {
        Some(d) => Ok(d),
        None => unsupported(format!("field \"{field}\" needs a date like 2024-05-01")),
    }
}

fn missing_flag(value: &Value, field: &str) -> Result<bool, Unsupported> {
    if value.is_null() {
        return Ok(true);
    }
    match value::as_bool(value) {
        Some(b) => Ok(b),
        None => unsupported(format!("field \"{field}\" needs true or false")),
    }
}

/// `prefix-of-lhs <cmp> value` for dates, so `2024` matches `2024-05-03T...`.
fn date_cmp(lhs: &str, cmp: &str, date: &str) -> Frag {
    Frag::new(
        format!("substr({lhs}, 1, length(?)) {cmp} ?"),
        vec![
            SqlValue::Text(date.to_owned()),
            SqlValue::Text(date.to_owned()),
        ],
    )
}

fn and(a: Frag, b: Frag) -> Frag {
    let mut params = a.params;
    params.extend(b.params);
    Frag::new(format!("({} AND {})", a.sql, b.sql), params)
}

fn or_null(lhs: &str, f: Frag) -> Frag {
    Frag::new(format!("({lhs} IS NULL OR {})", f.sql), f.params)
}

/// The condition for one comparison on one value expression.
fn predicate(
    lhs: &str,
    vt: ValueType,
    zero: bool,
    op: &Op,
    val: &Value,
    name: &str,
    now: Timestamp,
) -> Result<Frag, Unsupported> {
    if matches!(op, Op::IsMissing | Op::IsPresent) {
        let want_missing = (*op == Op::IsMissing) == missing_flag(val, name)?;
        let missing = match vt {
            ValueType::Text | ValueType::Date => format!("({lhs} IS NULL OR {lhs} = '')"),
            _ if zero => format!("{lhs} = 0"),
            _ => format!("{lhs} IS NULL"),
        };
        let sql = if want_missing {
            missing
        } else {
            format!("NOT {missing}")
        };
        return Ok(Frag::new(sql, vec![]));
    }
    let bad_op = || {
        unsupported(format!(
            "operator \"{op}\" does not apply to field \"{name}\""
        ))
    };
    match vt {
        ValueType::Text => {
            let one = |sql: String, p: String| Frag::new(sql, vec![SqlValue::Text(p)]);
            match op {
                Op::Is => Ok(one(
                    format!("{lhs} = ? COLLATE NOCASE"),
                    text_of(val, name)?,
                )),
                Op::IsNot => Ok(or_null(
                    lhs,
                    one(format!("{lhs} <> ? COLLATE NOCASE"), text_of(val, name)?),
                )),
                Op::Gt => Ok(one(
                    format!("{lhs} > ? COLLATE NOCASE"),
                    text_of(val, name)?,
                )),
                Op::Lt => Ok(one(
                    format!("{lhs} < ? COLLATE NOCASE"),
                    text_of(val, name)?,
                )),
                Op::Contains | Op::NotContains | Op::StartsWith | Op::EndsWith => {
                    let t = like_escape(&text_of(val, name)?);
                    let pattern = match op {
                        Op::StartsWith => format!("{t}%"),
                        Op::EndsWith => format!("%{t}"),
                        _ => format!("%{t}%"),
                    };
                    let like = one(format!("{lhs} LIKE ? ESCAPE '\\'"), pattern);
                    if *op == Op::NotContains {
                        Ok(or_null(
                            lhs,
                            Frag::new(format!("{lhs} NOT LIKE ? ESCAPE '\\'"), like.params),
                        ))
                    } else {
                        Ok(like)
                    }
                }
                Op::InTheRange => {
                    let Some((a, b)) = value::as_pair(val) else {
                        return unsupported(format!("\"{name}\" range needs two values"));
                    };
                    Ok(Frag::new(
                        format!("({lhs} >= ? COLLATE NOCASE AND {lhs} <= ? COLLATE NOCASE)"),
                        vec![
                            SqlValue::Text(text_of(a, name)?),
                            SqlValue::Text(text_of(b, name)?),
                        ],
                    ))
                }
                _ => bad_op(),
            }
        }
        ValueType::Number | ValueType::Rating => {
            let one = |cmp: &str| -> Result<Frag, Unsupported> {
                Ok(Frag::new(
                    format!("{lhs} {cmp} ?"),
                    vec![number_param(number_of(val, name)?)],
                ))
            };
            match op {
                Op::Is => one("="),
                Op::IsNot => Ok(or_null(lhs, one("<>")?)),
                Op::Gt => one(">"),
                Op::Lt => one("<"),
                Op::InTheRange => {
                    let Some((a, b)) = value::as_pair(val) else {
                        return unsupported(format!("\"{name}\" range needs two values"));
                    };
                    Ok(Frag::new(
                        format!("{lhs} BETWEEN ? AND ?"),
                        vec![
                            number_param(number_of(a, name)?),
                            number_param(number_of(b, name)?),
                        ],
                    ))
                }
                _ => bad_op(),
            }
        }
        ValueType::Boolean => {
            let Some(b) = value::as_bool(val) else {
                return unsupported(format!("field \"{name}\" needs true or false"));
            };
            let cmp = match op {
                Op::Is => "=",
                Op::IsNot => "<>",
                _ => return bad_op(),
            };
            Ok(Frag::new(
                format!("COALESCE({lhs}, 0) {cmp} ?"),
                vec![SqlValue::Integer(i64::from(b))],
            ))
        }
        ValueType::Date => match op {
            Op::Is => Ok(date_cmp(lhs, "=", &date_of(val, name)?)),
            Op::IsNot => Ok(or_null(lhs, date_cmp(lhs, "<>", &date_of(val, name)?))),
            Op::Before | Op::Lt => Ok(date_cmp(lhs, "<", &date_of(val, name)?)),
            Op::After | Op::Gt => Ok(date_cmp(lhs, ">", &date_of(val, name)?)),
            Op::InTheRange => {
                let Some((a, b)) = value::as_pair(val) else {
                    return unsupported(format!("\"{name}\" range needs two dates"));
                };
                Ok(and(
                    date_cmp(lhs, ">=", &date_of(a, name)?),
                    date_cmp(lhs, "<=", &date_of(b, name)?),
                ))
            }
            Op::InTheLast | Op::NotInTheLast => {
                let days = number_of(val, name)?;
                if days < 0.0 {
                    return unsupported(format!("\"{name}\" needs a non-negative day count"));
                }
                let threshold = now
                    .checked_sub(SignedDuration::from_secs((days * 86_400.0).round() as i64))
                    .or_else(|_| unsupported(format!("\"{name}\" reaches too far back")))?;
                let text = threshold.strftime("%Y-%m-%dT%H:%M:%SZ").to_string();
                let params = vec![SqlValue::Text(text)];
                if *op == Op::InTheLast {
                    Ok(Frag::new(format!("{lhs} >= ?"), params))
                } else {
                    Ok(or_null(lhs, Frag::new(format!("{lhs} < ?"), params)))
                }
            }
            _ => bad_op(),
        },
        ValueType::Playlist => unsupported(format!(
            "field \"{name}\" only works with inPlaylist and notInPlaylist"
        )),
    }
}

fn compile_rule(op: &Op, field: &Field, val: &Value, now: Timestamp) -> Result<Frag, Unsupported> {
    if let Op::Unknown(name) = op {
        return unsupported(format!("unknown operator \"{name}\""));
    }
    let name = field.name();
    let (vt, loc) = locate(field)?;

    if matches!(op, Op::InPlaylist | Op::NotInPlaylist) {
        if vt != ValueType::Playlist {
            return unsupported(format!("\"{op}\" needs the \"id\" field, not \"{name}\""));
        }
        let Some(id) = value::as_playlist_id(val) else {
            return unsupported("a playlist rule needs a playlist id");
        };
        let neg = if *op == Op::NotInPlaylist { "NOT " } else { "" };
        return Ok(Frag::new(
            format!(
                "s.id {neg}IN (SELECT ps.song_id FROM playlist_songs ps WHERE ps.playlist_id = ?)"
            ),
            vec![SqlValue::Text(id)],
        ));
    }

    match loc {
        Loc::Column { col, zero } => predicate(&col_expr(col, zero), vt, zero, op, val, name, now),
        Loc::Tag(tag) => {
            let exists = "EXISTS (SELECT 1 FROM song_tags t WHERE t.song_id = s.id AND t.name = ?";
            if matches!(op, Op::IsMissing | Op::IsPresent) {
                let want_missing = (*op == Op::IsMissing) == missing_flag(val, name)?;
                let neg = if want_missing { "NOT " } else { "" };
                return Ok(Frag::new(
                    format!("{neg}{exists} AND t.value <> '')"),
                    vec![SqlValue::Text(tag)],
                ));
            }
            let (inner_op, negate) = match op {
                Op::IsNot => (Op::Is, true),
                Op::NotContains => (Op::Contains, true),
                other => (other.clone(), false),
            };
            let inner = predicate("t.value", ValueType::Text, false, &inner_op, val, name, now)?;
            let neg = if negate { "NOT " } else { "" };
            let mut params = vec![SqlValue::Text(tag)];
            params.extend(inner.params);
            Ok(Frag::new(
                format!("{neg}{exists} AND {})", inner.sql),
                params,
            ))
        }
    }
}

fn compile_expr(expr: &Expr, now: Timestamp) -> Result<Frag, Unsupported> {
    match expr {
        Expr::All(items) | Expr::Any(items) => {
            let (joiner, empty) = if matches!(expr, Expr::All(_)) {
                (" AND ", "1 = 1")
            } else {
                (" OR ", "0 = 1")
            };
            if items.is_empty() {
                return Ok(Frag::new(empty, vec![]));
            }
            let mut parts = Vec::with_capacity(items.len());
            let mut params = Vec::new();
            for item in items {
                let frag = compile_expr(item, now)?;
                parts.push(frag.sql);
                params.extend(frag.params);
            }
            Ok(Frag::new(format!("({})", parts.join(joiner)), params))
        }
        Expr::Rule { op, field, value } => compile_rule(op, field, value, now),
        Expr::Raw(_) => unsupported("a rule this editor cannot read"),
    }
}

struct SortTerm {
    /// SQL for the key, or `None` for `random()`.
    expr: Option<String>,
    params: Vec<SqlValue>,
    nocase: bool,
    descending: bool,
}

fn sort_terms(criteria: &Criteria) -> Result<Vec<SortTerm>, Unsupported> {
    let mut terms = Vec::new();
    for key in criteria.sort_keys() {
        if key.field.eq_ignore_ascii_case("random") {
            terms.push(SortTerm {
                expr: None,
                params: vec![],
                nocase: false,
                descending: false,
            });
            continue;
        }
        let known = Field::Tag(key.field.clone());
        let (vt, loc) = locate(&known)?;
        let (expr, params) = match loc {
            Loc::Column { col, zero } => (col_expr(col, zero), vec![]),
            Loc::Tag(tag) => (
                "(SELECT min(t.value) FROM song_tags t WHERE t.song_id = s.id AND t.name = ?)"
                    .to_owned(),
                vec![SqlValue::Text(tag)],
            ),
        };
        terms.push(SortTerm {
            expr: Some(expr),
            params,
            nocase: vt == ValueType::Text,
            descending: key.descending,
        });
    }
    Ok(terms)
}

/// Compiles criteria to a query over the local library.
///
/// # Errors
///
/// [`Unsupported`] when a rule or sort key uses an unknown operator or field,
/// a field without local data, a value of the wrong type, or an operator that
/// does not apply to the field.
pub fn compile(criteria: &Criteria, opts: &CompileOptions) -> Result<CompiledQuery, Unsupported> {
    let frag = compile_expr(&criteria.expr, opts.now)?;
    let mut where_sql = frag.sql;
    let mut where_params = frag.params;
    if let Some(ids) = &opts.library_ids {
        if ids.is_empty() {
            where_sql = format!("({where_sql}) AND 0 = 1");
        } else {
            let marks = vec!["?"; ids.len()].join(", ");
            where_sql = format!("({where_sql}) AND s.library_id IN ({marks})");
            where_params.extend(ids.iter().map(|id| SqlValue::Integer(*id)));
        }
    }

    let terms = if opts.count_only {
        Vec::new()
    } else {
        sort_terms(criteria)?
    };
    let random = terms.iter().any(|t| t.expr.is_none());
    let limit = criteria.limit.filter(|n| *n > 0);
    let percent = criteria.limit_percent.filter(|n| *n > 0);

    if let Some(pct) = percent {
        return Ok(compile_percent(
            &where_sql,
            where_params,
            &terms,
            random,
            pct,
            opts,
        ));
    }

    let cap = match (limit, opts.page_limit) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    let mut params = where_params;
    if opts.count_only {
        let sql = if let Some(cap) = cap {
            params.push(SqlValue::Integer(i64::from(cap)));
            format!(
                "SELECT count(*) FROM (SELECT s.id FROM smart_songs s WHERE {where_sql} LIMIT ?)"
            )
        } else {
            format!("SELECT count(*) FROM smart_songs s WHERE {where_sql}")
        };
        return Ok(CompiledQuery { sql, params });
    }

    let mut order = Vec::new();
    for term in terms {
        match term.expr {
            None => order.push("random()".to_owned()),
            Some(expr) => {
                params.extend(term.params);
                order.push(order_item(&expr, term.nocase, term.descending));
            }
        }
    }
    if !random {
        order.push("s.id".to_owned());
    }
    let mut sql = format!(
        "SELECT s.id FROM smart_songs s WHERE {where_sql} ORDER BY {}",
        order.join(", ")
    );
    if let Some(cap) = cap {
        sql.push_str(" LIMIT ?");
        params.push(SqlValue::Integer(i64::from(cap)));
    }
    Ok(CompiledQuery { sql, params })
}

fn order_item(expr: &str, nocase: bool, descending: bool) -> String {
    let mut item = expr.to_owned();
    if nocase {
        item.push_str(" COLLATE NOCASE");
    }
    if descending {
        item.push_str(" DESC");
    }
    item
}

/// The `limitPercent` form: the matches go in a CTE so the count is known.
fn compile_percent(
    where_sql: &str,
    where_params: Vec<SqlValue>,
    terms: &[SortTerm],
    random: bool,
    pct: u8,
    opts: &CompileOptions,
) -> CompiledQuery {
    let mut params = Vec::new();
    if opts.count_only {
        params.extend(where_params);
        params.push(SqlValue::Integer(i64::from(pct)));
        let mut cap = "MAX(1, CAST(count(*) * ? / 100.0 AS INTEGER))".to_owned();
        if let Some(page) = opts.page_limit {
            cap = format!("MIN({cap}, ?)");
            params.push(SqlValue::Integer(i64::from(page)));
        }
        let sql = format!(
            "WITH m AS (SELECT s.id AS id FROM smart_songs s WHERE {where_sql}) \
             SELECT MIN(count(*), {cap}) FROM m"
        );
        return CompiledQuery { sql, params };
    }

    let mut select = String::from("s.id AS id");
    let mut order = Vec::new();
    for (i, term) in terms.iter().enumerate() {
        match &term.expr {
            None => order.push("random()".to_owned()),
            Some(expr) => {
                select.push_str(&format!(", {expr} AS k{i}"));
                params.extend(term.params.iter().cloned());
                order.push(order_item(&format!("k{i}"), term.nocase, term.descending));
            }
        }
    }
    if !random {
        order.push("id".to_owned());
    }
    params.extend(where_params);
    params.push(SqlValue::Integer(i64::from(pct)));
    let mut cap = "MAX(1, CAST((SELECT count(*) FROM m) * ? / 100.0 AS INTEGER))".to_owned();
    if let Some(page) = opts.page_limit {
        cap = format!("MIN({cap}, ?)");
        params.push(SqlValue::Integer(i64::from(page)));
    }
    let sql = format!(
        "WITH m AS (SELECT {select} FROM smart_songs s WHERE {where_sql}) \
         SELECT id FROM m ORDER BY {} LIMIT {cap}",
        order.join(", ")
    );
    CompiledQuery { sql, params }
}
