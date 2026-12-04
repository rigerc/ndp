//! Round-trip tests over hand-written `.nsp`-style fixtures.

use std::fs;
use std::path::Path;

use ndp_smart::{
    Criteria, Expr, Field, KnownField, Op, PickerGroup, ValueType, operators_for, templates,
};
use proptest::prelude::*;
use serde_json::{Value, json};

fn fixtures() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut out: Vec<_> = fs::read_dir(dir)
        .expect("fixtures dir")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "nsp"))
        .map(|p| {
            (
                p.file_name().expect("name").to_string_lossy().into_owned(),
                fs::read_to_string(&p).expect("read"),
            )
        })
        .collect();
    out.sort();
    out
}

#[test]
fn every_fixture_round_trips_exactly() {
    let all = fixtures();
    assert!(
        all.len() >= 8,
        "need at least 8 fixtures, found {}",
        all.len()
    );
    for (name, text) in all {
        let original: Value = serde_json::from_str(&text).expect("fixture is JSON");
        let criteria = Criteria::from_json(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(
            criteria.to_value(),
            original,
            "{name} changed on round trip"
        );
        // Through serde as well.
        let via_serde: Criteria = serde_json::from_str(&text).expect("serde");
        assert_eq!(
            serde_json::to_value(&via_serde).expect("to_value"),
            original,
            "{name}"
        );
        // And through text.
        let again = Criteria::from_json(&criteria.to_json_pretty()).expect("reparse");
        assert_eq!(again, criteria, "{name}");
    }
}

#[test]
fn fixture_key_order_survives() {
    let text = r#"{"name":"n","any":[{"is":{"title":"x"}}],"public":false,"limit":3}"#;
    let criteria = Criteria::from_json(text).expect("parse");
    let out = serde_json::to_string(&criteria.to_value()).expect("string");
    let keys: Vec<_> = serde_json::from_str::<serde_json::Map<String, Value>>(&out)
        .expect("map")
        .keys()
        .cloned()
        .collect();
    // Extra keys keep their order; modelled keys follow.
    assert_eq!(keys, ["name", "public", "any", "limit"]);
}

#[test]
fn parses_the_model() {
    let text = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/basic_all.nsp"),
    )
    .expect("read");
    let c = Criteria::from_json(&text).expect("parse");
    assert_eq!(c.sort.as_deref(), Some("random"));
    assert_eq!(c.limit, Some(100));
    assert_eq!(c.extra.get("name"), Some(&json!("Unplayed 70s jazz")));
    let Expr::All(rules) = &c.expr else {
        panic!("not all")
    };
    assert_eq!(rules.len(), 3);
    assert_eq!(
        rules[0],
        Expr::Rule {
            op: Op::Is,
            field: Field::Known(KnownField::Genre),
            value: json!("Jazz")
        }
    );
    // A different spelling of a built-in field is kept verbatim.
    let Expr::Rule { field, .. } = &rules[2] else {
        panic!("not rule")
    };
    assert_eq!(field, &Field::Tag("playCount".into()));
    assert_eq!(field.resolve(), Some(KnownField::PlayCount));
}

#[test]
fn unknown_parts_are_preserved_as_data() {
    let text = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/unknown_operator.nsp"),
    )
    .expect("read");
    let c = Criteria::from_json(&text).expect("parse");
    let Expr::All(rules) = &c.expr else { panic!() };
    assert!(matches!(&rules[1], Expr::Rule { op: Op::Unknown(n), .. } if n == "fuzzyMatch"));
}

#[test]
fn malformed_top_level_is_an_error() {
    assert!(Criteria::from_json("[]").is_err());
    assert!(Criteria::from_json("{}").is_err());
    assert!(Criteria::from_json(r#"{"all":[],"any":[]}"#).is_err());
    assert!(Criteria::from_json(r#"{"all":{}}"#).is_err());
    assert!(Criteria::from_json(r#"{"all":[],"limit":-1}"#).is_err());
    assert!(Criteria::from_json(r#"{"all":[],"limitPercent":300}"#).is_err());
    assert!(Criteria::from_json(r#"{"all":[],"order":"sideways"}"#).is_err());
}

#[test]
fn sort_keys_parse_prefixes_and_order() {
    let mut c = Criteria::from_json(r#"{"all":[],"sort":"-year, title,+album"}"#).expect("parse");
    let keys = c.sort_keys();
    let view: Vec<_> = keys
        .iter()
        .map(|k| (k.field.as_str(), k.descending))
        .collect();
    assert_eq!(view, [("year", true), ("title", false), ("album", false)]);
    c.order = Some(ndp_smart::Order::Desc);
    let view: Vec<_> = c.sort_keys().iter().map(|k| k.descending).collect();
    assert_eq!(view, [false, true, true]);
}

#[test]
fn catalog_is_consistent() {
    assert_eq!(Op::KNOWN.len(), 17);
    for f in KnownField::ALL {
        assert_eq!(KnownField::from_name(f.name()), Some(*f));
        assert_eq!(f.name(), f.name().to_lowercase());
    }
    for g in PickerGroup::ALL {
        assert!(KnownField::in_group(g).count() > 0, "{g:?} is empty");
    }
    assert!(operators_for(ValueType::Date).contains(&Op::InTheLast));
    for vt in [
        ValueType::Text,
        ValueType::Number,
        ValueType::Boolean,
        ValueType::Rating,
        ValueType::Playlist,
    ] {
        assert!(!operators_for(vt).contains(&Op::InTheLast), "{vt:?}");
    }
    assert_eq!(
        operators_for(ValueType::Playlist),
        [Op::InPlaylist, Op::NotInPlaylist]
    );
    assert!(!operators_for(ValueType::Text).contains(&Op::InPlaylist));
    for op in Op::KNOWN {
        assert_eq!(Op::from_name(op.as_str()), op);
    }
}

#[test]
fn templates_are_valid_and_round_trip() {
    for c in [
        templates::recently_added(),
        templates::never_played(),
        templates::top_rated(),
        templates::forgotten_favourites(),
    ] {
        assert!(c.validate().is_empty(), "{:?}", c.validate());
        assert_eq!(Criteria::from_value(c.to_value()).expect("parse"), c);
    }
}

#[test]
fn validation_finds_problems() {
    let c = Criteria::from_json(
        r#"{"all":[{"any":[]},{"inTheRange":{"year":[1990]}},{"inTheLast":{"title":3}},
        {"is":{"year":"abc"}},{"nope":{"year":1}},{"inPlaylist":{"id":""}}],"limitPercent":0}"#,
    )
    .expect("parse");
    let issues = c.validate();
    let paths: Vec<_> = issues.iter().map(|i| i.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "all[0].any",
            "all[1]",
            "all[2]",
            "all[3]",
            "all[4]",
            "all[5]",
            "limitPercent"
        ],
        "{issues:?}"
    );
    let c = Criteria::from_json(r#"{"all":[],"limitPercent":101}"#).expect("parse");
    assert!(c.validate().iter().any(|i| i.path == "limitPercent"));
}

// ---- property test ----

fn arb_scalar() -> impl Strategy<Value = Value> {
    prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::from),
        any::<i32>().prop_map(Value::from),
        "[a-zA-Z0-9 _-]{0,8}".prop_map(Value::from),
    ]
}

fn arb_value() -> impl Strategy<Value = Value> {
    prop_oneof![
        arb_scalar(),
        prop::collection::vec(arb_scalar(), 0..3).prop_map(Value::Array),
        prop::collection::vec(("[a-z]{1,4}", arb_scalar()), 0..3)
            .prop_map(|kv| Value::Object(kv.into_iter().collect())),
    ]
}

fn arb_op() -> impl Strategy<Value = Op> {
    prop_oneof![
        prop::sample::select(Op::KNOWN.to_vec()),
        prop::sample::select(vec!["frobnicate", "Is", "IN_RANGE", "near"])
            .prop_map(|s| Op::Unknown(s.to_owned())),
    ]
}

fn arb_field() -> impl Strategy<Value = Field> {
    prop_oneof![
        prop::sample::select(KnownField::ALL.to_vec()).prop_map(Field::Known),
        "[a-zA-Z_]{1,10}".prop_map(Field::Tag),
    ]
}

fn arb_expr() -> impl Strategy<Value = Expr> {
    let leaf = prop_oneof![
        (arb_op(), arb_field(), arb_value()).prop_map(|(op, field, value)| Expr::Rule {
            op,
            field,
            value
        }),
        arb_value().prop_map(Expr::Raw),
    ];
    leaf.prop_recursive(4, 24, 4, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..4).prop_map(Expr::All),
            prop::collection::vec(inner, 0..4).prop_map(Expr::Any),
        ]
    })
}

fn arb_criteria() -> impl Strategy<Value = Criteria> {
    (
        arb_expr().prop_map(|e| match e {
            Expr::All(_) | Expr::Any(_) => e,
            other => Expr::All(vec![other]),
        }),
        prop::option::of("[-+a-z,]{0,12}"),
        prop::option::of(prop_oneof![
            Just(ndp_smart::Order::Asc),
            Just(ndp_smart::Order::Desc)
        ]),
        prop::option::of(any::<u32>()),
        prop::option::of(any::<u8>()),
        prop::collection::vec(("(name|comment|public|zz[a-z]{0,3})", arb_value()), 0..3),
    )
        .prop_map(
            |(expr, sort, order, limit, limit_percent, extra)| Criteria {
                expr,
                sort,
                order,
                limit,
                limit_percent,
                extra: extra.into_iter().collect(),
            },
        )
}

proptest! {
    #[test]
    fn serialize_parse_serialize_is_stable(c in arb_criteria()) {
        let first = c.to_value();
        let parsed = Criteria::from_value(first.clone()).expect("own output parses");
        prop_assert_eq!(parsed.to_value(), first.clone());
        // Text form too.
        let text = serde_json::to_string(&first).expect("text");
        let reparsed = Criteria::from_json(&text).expect("text parses");
        prop_assert_eq!(reparsed.to_value(), first);
    }

    #[test]
    fn arbitrary_json_never_panics_and_valid_input_is_preserved(v in arb_value()) {
        let wrapped = json!({"all": [v.clone()]});
        let c = Criteria::from_value(wrapped.clone()).expect("wrapped parses");
        prop_assert_eq!(c.to_value(), wrapped);
        let _ = c.validate();
    }
}
