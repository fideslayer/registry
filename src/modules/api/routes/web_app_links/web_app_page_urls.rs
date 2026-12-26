use super::{home_page_url, path_segment, query_value};

/// Query string that names the pull request, or empty when the PR number is unknown.
fn pull_request_query(repository: &str, pr: Option<u64>, sha: &str) -> String {
    pr.map_or_else(String::new, |pr| {
        format!(
            "?repository={}&pr={pr}&sha={}",
            query_value(repository),
            query_value(sha)
        )
    })
}

/// Builds the verdict page link `<base>/systems/<system>/runs/<run>/verdict?repository=&pr=&sha=`.
pub(crate) fn verdict_page_url(
    base: Option<&str>,
    system_id: &str,
    run_id: &str,
    repository: &str,
    pr: Option<u64>,
    sha: &str,
) -> Option<String> {
    let (system_id, run_id) = (path_segment(system_id), path_segment(run_id));
    home_page_url(base).map(|base| {
        format!(
            "{base}/systems/{system_id}/runs/{run_id}/verdict{}",
            pull_request_query(repository, pr, sha)
        )
    })
}

/// Builds the not-applicable page `<base>/systems/<system>/not-applicable?repository=&pr=&sha=`.
pub(crate) fn not_applicable_page_url(
    base: Option<&str>,
    system_id: &str,
    repository: &str,
    pr: Option<u64>,
    sha: &str,
) -> Option<String> {
    let system_id = path_segment(system_id);
    home_page_url(base).map(|base| {
        format!(
            "{base}/systems/{system_id}/not-applicable{}",
            pull_request_query(repository, pr, sha)
        )
    })
}

/// Builds the enforcement-off page link that names the pull request, or `None` when no base is set.
pub(crate) fn enforcement_off_page_url(
    base: Option<&str>,
    system_id: &str,
    repository: &str,
    pr: u64,
    head_sha: &str,
) -> Option<String> {
    let (system_id, repository, head_sha) = (
        path_segment(system_id),
        query_value(repository),
        query_value(head_sha),
    );
    home_page_url(base).map(|base| {
        format!(
            "{base}/systems/{system_id}/enforcement-off\
             ?repository={repository}&pr={pr}&sha={head_sha}"
        )
    })
}

/// Builds the no-run page `<base>/systems/<system>/no-run?repository=&pr=&sha=`, with no Run.
pub(crate) fn no_run_page_url(
    base: Option<&str>,
    system_id: &str,
    repository: &str,
    pr: Option<u64>,
    sha: &str,
) -> Option<String> {
    let system_id = path_segment(system_id);
    home_page_url(base).map(|base| {
        format!(
            "{base}/systems/{system_id}/no-run{}",
            pull_request_query(repository, pr, sha)
        )
    })
}
