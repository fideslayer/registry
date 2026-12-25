use super::{github_context::save_github_context, save_run, ApiError, EnvironmentRef, RunGithubContext, StoredRun};

/// Saves a Run and its optional GitHub context on one connection, all or nothing.
pub(super) fn save_run_atomically(
    db: &mut postgres::Client,
    stored: &StoredRun,
    github: Option<(&RunGithubContext, i64)>,
) -> Result<(), ApiError> {
    db.batch_execute("BEGIN")?;
    let result = lock_flow(db, stored).and_then(|()| save_run(db, stored)).and_then(|()| {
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

/// Locks the Flow until the Run is saved, so the Flow cannot change its System in between.
/// Refuses an Environment of a System that does not own the Flow.
fn lock_flow(db: &mut postgres::Client, stored: &StoredRun) -> Result<(), ApiError> {
    let select = "SELECT data::jsonb ->> 'system_id' FROM flows WHERE id = $1 FOR SHARE";
    let row = db.query_opt(select, &[&stored.run.flow_id])?;
    let owner: Option<String> = row.ok_or(ApiError::NotFound)?.get(0);
    // A stored System id may carry spaces; the flow check trims it, so the lock compares it trimmed too.
    let owner = owner.as_deref().map(str::trim);
    let environment = stored.run.environment.as_ref();
    let scope = environment.and_then(EnvironmentRef::scoped_system_id);
    if scope.is_some() && scope != owner {
        return Err(ApiError::Conflict(
            "the environment belongs to another System than the flow; load the flow again".into(),
        ));
    }
    Ok(())
}
