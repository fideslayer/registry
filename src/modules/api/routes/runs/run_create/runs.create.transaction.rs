use super::{github_context::save_github_context, save_run, ApiError, RunGithubContext, StoredRun};

/// Saves a Run and its optional GitHub context on one connection, all or nothing.
pub(super) fn save_run_atomically(
    db: &mut postgres::Client,
    stored: &StoredRun,
    github: Option<(&RunGithubContext, i64)>,
) -> Result<(), ApiError> {
    db.batch_execute("BEGIN")?;
    let result = save_run(db, stored).and_then(|()| {
        github.map_or(Ok(()), |(github, pr_number)| {
            save_github_context(db, &stored.run.id, github, pr_number)
        })
    });
    if let Err(error) = result {
        // The first error wins; a failed rollback status does not replace it.
        let _rollback_status = db.batch_execute("ROLLBACK");
        return Err(error);
    }
    db.batch_execute("COMMIT")?;
    Ok(())
}
