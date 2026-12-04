//! Starting points for the editor.

use serde_json::json;

use crate::criteria::{Criteria, Expr, Order};
use crate::field::{Field, KnownField};
use crate::op::Op;

fn rule(op: Op, field: KnownField, value: serde_json::Value) -> Expr {
    Expr::Rule {
        op,
        field: Field::Known(field),
        value,
    }
}

/// Songs added in the last 30 days, newest first.
pub fn recently_added() -> Criteria {
    Criteria {
        sort: Some("dateadded".into()),
        order: Some(Order::Desc),
        limit: Some(100),
        ..Criteria::new(Expr::All(vec![rule(
            Op::InTheLast,
            KnownField::DateAdded,
            json!(30),
        )]))
    }
}

/// Songs that have never been played, in random order.
pub fn never_played() -> Criteria {
    Criteria {
        sort: Some("random".into()),
        limit: Some(100),
        ..Criteria::new(Expr::All(vec![rule(
            Op::Is,
            KnownField::PlayCount,
            json!(0),
        )]))
    }
}

/// Songs rated four or five stars, best first.
pub fn top_rated() -> Criteria {
    Criteria {
        sort: Some("rating".into()),
        order: Some(Order::Desc),
        limit: Some(100),
        ..Criteria::new(Expr::All(vec![rule(Op::Gt, KnownField::Rating, json!(3))]))
    }
}

/// Loved songs not played for 180 days, longest-neglected first.
pub fn forgotten_favourites() -> Criteria {
    Criteria {
        sort: Some("lastplayed".into()),
        order: Some(Order::Asc),
        limit: Some(100),
        ..Criteria::new(Expr::All(vec![
            rule(Op::Is, KnownField::Loved, json!(true)),
            rule(Op::NotInTheLast, KnownField::LastPlayed, json!(180)),
        ]))
    }
}
