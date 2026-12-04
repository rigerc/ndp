//! Smart playlist rules for Segue.
//!
//! This crate has no UI or database dependency. It provides:
//!
//! - the rule model ([`Criteria`], [`Expr`], [`Field`], [`Op`]) with serde
//!   that matches Navidrome's `.nsp` JSON exactly, so rules round-trip
//!   without loss (unknown operators and fields are kept verbatim);
//! - the field catalog ([`KnownField`], [`PickerGroup`], [`ValueType`],
//!   [`operators_for`]) that drives the editor;
//! - [`Criteria::validate`] and the four starting [`templates`];
//! - [`compile`], which turns criteria into parameterised SQL over the
//!   library's `smart_songs` view.

mod compile;
mod criteria;
mod field;
mod op;
pub mod templates;
mod validate;
mod value;

pub use compile::{CompileOptions, CompiledQuery, SqlValue, Unsupported, compile};
pub use criteria::{Criteria, Expr, Order, ParseError, SortKey};
pub use field::{Field, FieldInfo, KnownField, PickerGroup, Source, ValueType, operators_for};
pub use op::Op;
pub use validate::Issue;
