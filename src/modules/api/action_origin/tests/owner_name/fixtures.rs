const WORKSPACE: &str = "ws-main";
const SYSTEM: &str = "00000000-0000-0000-0000-0000000000d1";
const OTHER_SYSTEM: &str = "00000000-0000-0000-0000-0000000000d2";
const OWNER: &str = "owner-1";

/// A fully migrated test database.
fn migrated() -> Client {
    let mut db = test_database();
    migrations::run(&mut db).expect("all migrations apply");
    db
}

/// Adds a System in `workspace` (once), then a Flow and a reviewed Run `run` on it.
/// The Run data carries the fields `load_run` needs, including a review decision, so a
/// recorded review shows its actor even when the Run is only seeded for this test.
fn seed_run(db: &mut Client, workspace: &str, system: &str, run: &str) {
    db.batch_execute(&format!(
        "INSERT INTO systems (id, name, workspace_id, created_at) VALUES (('{system}')::uuid, '{system}', '{workspace}', 'now') ON CONFLICT DO NOTHING; \
         INSERT INTO flows (id, data, created_at) VALUES ('{run}-flow', '{{\"system_id\":\"{system}\"}}', 'now'); \
         INSERT INTO runs (id, flow_id, data, created_at) VALUES ('{run}', '{run}-flow', '{{\"id\":\"{run}\",\"flow_id\":\"{run}-flow\",\"status\":\"done\",\"review_decision\":\"pass\",\"created_at\":\"2026-01-01T00:00:00Z\"}}', 'now');"
    ))
    .expect("run seeded");
}

/// Adds a Report on `system`.
fn seed_report(db: &mut Client, system: &str, id: &str) {
    db.execute(
        "INSERT INTO reports (id, system_id, data, created_at, updated_at) VALUES ($1, ($2::text)::uuid, '{}', 'now', 'now')",
        &[&id, &system],
    )
    .expect("report seeded");
}

/// Soft-deletes `run` and its System.
fn soft_delete(db: &mut Client, system: &str, run: &str) {
    db.batch_execute(&format!(
        "UPDATE runs SET deleted_at = 'then' WHERE id = '{run}'; UPDATE systems SET deleted_at = 'then' WHERE id = '{system}';"
    ))
    .expect("soft delete");
}

/// Records one origin row by `subject`. `mcp` is an agent, `ui` a person.
fn origin_as(
    db: &mut Client,
    record: (&str, &str),
    channel: &str,
    subject: &str,
    name: Option<&str>,
    at: &str,
) {
    db.execute(
        "INSERT INTO action_origins (record_type, record_id, channel, subject, subject_name, created_at) VALUES ($1, $2, $3, $4, $5, $6)",
        &[&record.0, &record.1, &channel, &subject, &name, &at],
    )
    .expect("origin recorded");
}

/// Records one origin row by the owner.
fn origin(db: &mut Client, record: (&str, &str), channel: &str, name: Option<&str>, at: &str) {
    origin_as(db, record, channel, OWNER, name, at);
}

/// The start and review actors of `run`.
fn actors(db: &mut Client, run: &str) -> (Option<RecordActor>, Option<RecordActor>) {
    crate::modules::api::action_origin_actor_read::load_run_actors(db, run).expect("actors")
}

/// The name shown as the owner of the agent review of `run`.
fn owner_of(db: &mut Client, run: &str) -> Option<String> {
    actors(db, run).1.and_then(|actor| actor.subject_name)
}
