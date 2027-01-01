use backend::domain::models::logger::{Meta, MetaValue, ParseFormatError, ParseLevelError};
use std::collections::BTreeMap;

#[test]
fn metadata_conversions_and_error_capture_are_string_safe() {
    let mut meta = Meta::new();
    meta.insert("string".into(), "value".into());
    meta.insert("integer".into(), (-1_i64).into());
    meta.insert("unsigned".into(), 2_u64.into());
    meta.insert("float".into(), 1.5_f64.into());
    meta.insert("bool".into(), true.into());
    meta.insert("null".into(), MetaValue::Null);
    assert_eq!(meta.get("integer"), Some(&MetaValue::Integer(-1)));
    assert_eq!(meta.get("bool"), Some(&MetaValue::Bool(true)));
    let error = "boom".parse::<u8>().unwrap_err();
    assert_eq!(
        MetaValue::from_error(&error),
        MetaValue::String(error.to_string())
    );
    assert!(format!("{ParseLevelError}").contains("NONE"));
    assert!(format!("{ParseFormatError}").contains("plain"));
}
