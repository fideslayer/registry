use super::Tags;

#[test]
fn construction_trims_drops_blanks_and_retains_first_ascii_case_spelling() {
    let tags = Tags::try_from(vec![
        " smoke ".to_string(),
        " ".to_string(),
        "SMOKE".to_string(),
        "checkout".to_string(),
    ])
    .expect("valid tags");

    assert_eq!(tags.as_ref(), ["smoke", "checkout"]);
}

#[test]
fn construction_rejects_more_than_twenty_raw_entries() {
    let error = Tags::try_from((0..21).map(|index| index.to_string()).collect::<Vec<_>>())
        .expect_err("raw entry limit");

    assert_eq!(
        error.to_string(),
        "bad request: at most 20 tags are allowed"
    );
}

#[test]
fn construction_counts_unicode_scalars_for_the_length_limit() {
    let accepted = Tags::try_from(vec!["\u{e9}".repeat(64)]).expect("64 scalar tag");
    assert_eq!(accepted.as_ref()[0].chars().count(), 64);

    let error = Tags::try_from(vec!["\u{e9}".repeat(65)]).expect_err("65 scalar tag");
    assert_eq!(
        error.to_string(),
        "bad request: each tag must contain between 1 and 64 characters"
    );
}

#[test]
fn deserialization_validates_and_normalizes_at_the_boundary() {
    let tags: Tags = serde_json::from_value(serde_json::json!([" smoke ", "SMOKE", "checkout"]))
        .expect("valid serialized tags");

    assert_eq!(tags.as_ref(), ["smoke", "checkout"]);
    assert!(serde_json::from_value::<Tags>(serde_json::json!(["x".repeat(65)])).is_err());
}

#[test]
fn serialization_round_trip_preserves_normalized_tags() {
    let tags =
        Tags::try_from(vec![" smoke ".to_string(), "checkout".to_string()]).expect("valid tags");
    let serialized = serde_json::to_value(&tags).expect("serialize tags");
    let decoded: Tags = serde_json::from_value(serialized.clone()).expect("deserialize tags");

    assert_eq!(serialized, serde_json::json!(["smoke", "checkout"]));
    assert_eq!(decoded, tags);
}
