use super::manifest::Entries;
use ron::from_str as parse_ron;

#[test]
fn duplicate_roles_are_an_error() {
    assert!(parse_ron::<Entries>(r#"{"title":"a","title":"b"}"#).is_err());
}
