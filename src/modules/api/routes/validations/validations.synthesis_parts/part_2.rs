/// Performs the `blockers_and_gaps_to_questions` internal operation.
fn blockers_and_gaps_to_questions(blockers: &[String], gaps: &[String]) -> Vec<String> {
    blockers
        .iter()
        .chain(gaps.iter())
        .map(|item| format!("What follow-up is needed for {item}?"))
        .collect()
}

#[cfg(test)]
#[path = "../validations.synthesis_tests.rs"]
mod tests;
