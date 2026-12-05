use super::*;

#[test]
fn exactly_one_link_is_acted_on_and_zero_or_many_are_not() {
    assert_eq!(single_link(vec!["system"]), Some("system"));
    assert_eq!(single_link::<&str>(vec![]), None);
    assert_eq!(single_link(vec!["one", "two"]), None);
}
