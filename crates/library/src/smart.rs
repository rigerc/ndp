//! Runs smart playlist criteria against the local library.
//!
//! `ndp-smart` compiles criteria to SQL over the `smart_songs` view; this
//! module binds the parameters and runs the query.

use ndp_smart::{CompileOptions, Criteria, SqlValue, compile};
use rusqlite::params_from_iter;
use rusqlite::types::Value;

use crate::db::Library;
use crate::error::Result;
use crate::model::SongRow;

fn to_value(v: SqlValue) -> Value {
    match v {
        SqlValue::Null => Value::Null,
        SqlValue::Integer(n) => Value::Integer(n),
        SqlValue::Real(x) => Value::Real(x),
        SqlValue::Text(s) => Value::Text(s),
    }
}

fn params(values: Vec<SqlValue>) -> Vec<Value> {
    values.into_iter().map(to_value).collect()
}

impl Library {
    /// The songs `criteria` selects, in the order its `sort` gives.
    ///
    /// `opts.count_only` is ignored. Returns [`Error::Unsupported`] when the
    /// criteria use something that cannot be evaluated locally.
    ///
    /// [`Error::Unsupported`]: crate::Error::Unsupported
    pub fn smart_query(&self, criteria: &Criteria, opts: &CompileOptions) -> Result<Vec<SongRow>> {
        let opts = CompileOptions {
            count_only: false,
            ..opts.clone()
        };
        let q = compile(criteria, &opts)?;
        self.query_smart(&q.sql, params(q.params))
    }

    /// How many songs `criteria` selects, with `limit` and `limitPercent`
    /// (and `opts.page_limit`) applied.
    ///
    /// `opts.count_only` is ignored. See [`Library::smart_query`] for errors.
    pub fn smart_count(&self, criteria: &Criteria, opts: &CompileOptions) -> Result<u64> {
        let opts = CompileOptions {
            count_only: true,
            ..opts.clone()
        };
        let q = compile(criteria, &opts)?;
        let n: i64 = self
            .read(|c| Ok(c.query_row(&q.sql, params_from_iter(params(q.params)), |r| r.get(0))?))?;
        Ok(n.max(0) as u64)
    }
}
