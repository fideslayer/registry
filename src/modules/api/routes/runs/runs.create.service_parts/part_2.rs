/// Calls the runtime manager start endpoint and merges its response.
#[expect(
    dead_code,
    reason = "managed remote execution remains unavailable while the runtime is WIP"
)]
pub(crate) async fn start_manager_run(
    state: &AppState,
    flow: &Flow,
    stored: &mut StoredRun,
) -> Result<(), ApiError> {
    let (environment_settings, reports) =
        state.with_db(|db| Ok((load_environment_settings(db)?, load_reports(db)?)))?;
    let manager_start = manager_start_payload(
        flow,
        &stored.run,
        &environment_settings,
        &reports,
        &state.settings.api_base_url,
    )?;
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    match state
        .client
        .post(format!("{}/start", state.settings.manager_base_url))
        .headers(trace_headers)
        .json(&manager_start)
        .send()
        .await
    {
        Ok(response) if response.status().is_success() => {
            let body: Value = response.json().await?;
            stored.manager_current = body.get("current").cloned();
            let status = status_from_current(stored.manager_current.as_ref());
            merge_from_manager(stored, &status);
        }
        Ok(response) => manager_start_failed(stored, &format!("HTTP {}", response.status())),
        Err(error) => manager_start_failed(stored, &error.to_string()),
    }
    Ok(())
}

/// Builds the runtime manager start payload for a run.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "managed remote execution remains unavailable while the runtime is WIP"
    )
)]
pub(crate) fn manager_start_payload(
    flow: &Flow,
    run: &Run,
    settings: &EnvironmentSettings,
    reports: &[super::Report],
    api_base_url: &str,
) -> Result<Value, ApiError> {
    let run_prefix = run.id.chars().take(8).collect::<String>();
    let environment = selected_environment(settings, run);
    let environment_key = run
        .environment
        .as_ref()
        .map(|reference| reference.key().as_str());
    let system_name = environment.and_then(|item| item.system_name.as_deref());
    let artifacts_s3_prefix = format!("runs/{}", run.id);
    let langsmith_metadata = serde_json::json!({
        "fideslayer_run_id": run.id,
        "fideslayer_flow_id": flow.id,
        "fideslayer_system_name": system_name,
        "fideslayer_environment_key": environment_key,
        "fideslayer_trace_id": adapter_trace_id(&run.id),
        "fideslayer_trigger": run.trigger,
    });
    let trace_context = adapter_trace_context(flow, run);
    Ok(serde_json::json!({
        "name": format!("fideslayer-run-{run_prefix}"),
        "env": {
            "BRIDGE_FIDESLAYER_TASK_JSON": serde_json::to_string(&startup_task(flow, run, settings, reports))?,
            "FIDESLAYER_RUN_ID": run.id,
            "FIDESLAYER_FLOW_ID": flow.id,
            "FIDESLAYER_SYSTEM_NAME": system_name,
            "FIDESLAYER_ENVIRONMENT_SYSTEM_ID": run.environment.as_ref().map(super::environment_ref::EnvironmentRef::system_id),
            "FIDESLAYER_ENVIRONMENT_KEY": environment_key,
            "FIDESLAYER_API_BASE_URL": api_base_url.trim_end_matches('/'),
            "FIDESLAYER_ARTIFACTS_S3_PREFIX": artifacts_s3_prefix,
            "BRIDGE_TRACE_CONTEXT_JSON": trace_context.to_string(),
            "OTEL_TRACE_CONTEXT": trace_context.to_string(),
            "LANGSMITH_METADATA": langsmith_metadata.to_string(),
            "LANGSMITH_PI_METADATA": langsmith_metadata.to_string()
        }
    }))
}
