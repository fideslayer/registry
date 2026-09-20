use super::validate;
use std::collections::HashSet;

#[test]
fn dsr_requests_state_setup_without_a_selected_flow() {
    assert!(validate("/dsr Open FidesLayer and have a short chat.", &HashSet::new()).is_ok());
    assert!(validate("First /dsr reach the profile, then resize.", &HashSet::new()).is_ok());
}

#[test]
fn dsr_does_not_exempt_unknown_composition_references() {
    for instructions in ["/dsr-unknown start", "/dsr/missing start", "/dsr start then /missing"] {
        assert!(validate(instructions, &HashSet::new()).is_err());
    }
}

#[test]
fn dsr_can_coexist_with_selected_flow_references() {
    let names = HashSet::from(["login"]);
    assert!(validate("/login then /dsr reach the profile", &names).is_ok());
}
