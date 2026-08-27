/// Marks a run failed because manager startup did not produce a trustworthy run.
#[expect(
    dead_code,
    reason = "managed remote execution remains unavailable while the runtime is WIP"
)]
fn manager_start_failed(stored: &mut StoredRun, reason: &str) {
    stored.run.status = RunStatus::Failed;
    stored.run.report = Some(format!("manager start failed: {reason}"));
    stored.run.finished_at = Some(now_iso());
}

/// Selects the concrete System-scoped Environment for this Run.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "managed remote execution remains unavailable while the runtime is WIP"
    )
)]
fn selected_environment<'settings>(
    settings: &'settings EnvironmentSettings,
    run: &Run,
) -> Option<&'settings DeploymentEnvironment> {
    run.environment.as_ref().and_then(|reference| {
        settings
            .environments
            .iter()
            .find(|environment| environment.reference == *reference)
    })
}
