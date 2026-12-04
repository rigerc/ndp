//! The generated OpenAPI document must equal the committed file.
//!
//! `UPDATE_OPENAPI=1 cargo test -p ndp-remote --test openapi` rewrites it.

use std::path::PathBuf;

fn committed_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("openapi.json")
}

#[test]
fn committed_spec_matches_the_generated_one() {
    let generated = ndp_remote::openapi::generate_json();
    let path = committed_path();
    if std::env::var_os("UPDATE_OPENAPI").is_some() {
        std::fs::write(&path, &generated).expect("write openapi.json");
        return;
    }
    let committed = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        committed == generated,
        "crates/remote/openapi.json is stale. Run `UPDATE_OPENAPI=1 cargo test -p ndp-remote --test openapi` and commit the result."
    );
}

#[test]
fn generation_is_deterministic() {
    assert_eq!(
        ndp_remote::openapi::generate_json(),
        ndp_remote::openapi::generate_json()
    );
}

/// Every `$ref` in the committed spec points at a defined component, so
/// client generators can build it without patching.
#[test]
fn every_schema_reference_resolves() {
    let spec: serde_json::Value = serde_json::from_str(include_str!("../openapi.json")).unwrap();
    let defined = spec["components"]["schemas"].as_object().unwrap();
    let mut missing = Vec::new();
    let mut stack = vec![&spec];
    while let Some(node) = stack.pop() {
        match node {
            serde_json::Value::Object(map) => {
                if let Some(serde_json::Value::String(r)) = map.get("$ref")
                    && let Some(name) = r.strip_prefix("#/components/schemas/")
                    && !defined.contains_key(name)
                {
                    missing.push(name.to_owned());
                }
                stack.extend(map.values());
            }
            serde_json::Value::Array(items) => stack.extend(items),
            _ => {}
        }
    }
    assert!(missing.is_empty(), "undefined schemas: {missing:?}");
}
