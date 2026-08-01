use rusqlite::{params, Connection, OptionalExtension};

use super::{ApiError, EnvironmentSettings, Flow, ReleaseCheck, Schedule, StoredRun};

/// Settings-table key for shared system environment prompts.
const ENVIRONMENT_SETTINGS_KEY: &str = "environment_settings";

/// Init db operation for the product API server.
pub(crate) fn init_db(db: &Connection) -> Result<(), ApiError> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS flows (
            id TEXT PRIMARY KEY,
            data TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS runs (
            id TEXT PRIMARY KEY,
            flow_id TEXT NOT NULL,
            data TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY(flow_id) REFERENCES flows(id)
        );
        CREATE TABLE IF NOT EXISTS schedules (
            id TEXT PRIMARY KEY,
            flow_id TEXT NOT NULL,
            data TEXT NOT NULL,
            next_run_at TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY(flow_id) REFERENCES flows(id)
        );
        CREATE TABLE IF NOT EXISTS release_checks (
            id TEXT PRIMARY KEY,
            data TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            data TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS system_members (
            system_id TEXT NOT NULL,
            user_id TEXT NOT NULL,
            role TEXT NOT NULL,
            created_at TEXT NOT NULL,
            PRIMARY KEY(system_id, user_id)
        );",
    )?;
    Ok(())
}

/// Load flows operation for the product API server.
pub(crate) fn load_flows(db: &Connection) -> Result<Vec<Flow>, ApiError> {
    let mut statement = db.prepare("SELECT data FROM flows ORDER BY created_at DESC")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    rows.map(|row| Ok(serde_json::from_str(&row?)?)).collect()
}

/// Load flow operation for the product API server.
pub(crate) fn load_flow(db: &Connection, id: &str) -> Result<Option<Flow>, ApiError> {
    let data: Option<String> = db
        .query_row("SELECT data FROM flows WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .optional()?;
    data.map(|value| Ok(serde_json::from_str(&value)?))
        .transpose()
}

/// Save flow operation for the product API server.
pub(crate) fn save_flow(db: &Connection, flow: &Flow) -> Result<(), ApiError> {
    db.execute(
        "INSERT OR REPLACE INTO flows (id, data, created_at) VALUES (?1, ?2, ?3)",
        params![flow.id, serde_json::to_string(flow)?, flow.created_at],
    )?;
    Ok(())
}

/// Load shared environment settings for product runs.
pub(crate) fn load_environment_settings(db: &Connection) -> Result<EnvironmentSettings, ApiError> {
    let data: Option<String> = db
        .query_row(
            "SELECT data FROM settings WHERE key = ?1",
            [ENVIRONMENT_SETTINGS_KEY],
            |row| row.get(0),
        )
        .optional()?;
    data.map(|value| Ok(serde_json::from_str(&value)?))
        .transpose()
        .map(Option::unwrap_or_default)
}

/// Save shared environment settings for product runs.
pub(crate) fn save_environment_settings(
    db: &Connection,
    settings: &EnvironmentSettings,
) -> Result<(), ApiError> {
    db.execute(
        "INSERT OR REPLACE INTO settings (key, data) VALUES (?1, ?2)",
        params![ENVIRONMENT_SETTINGS_KEY, serde_json::to_string(settings)?],
    )?;
    Ok(())
}

/// Load runs operation for the product API server.
pub(crate) fn load_runs(db: &Connection) -> Result<Vec<StoredRun>, ApiError> {
    let mut statement = db.prepare("SELECT data FROM runs ORDER BY created_at DESC")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    rows.map(|row| Ok(serde_json::from_str(&row?)?)).collect()
}

/// Load run operation for the product API server.
pub(crate) fn load_run(db: &Connection, id: &str) -> Result<Option<StoredRun>, ApiError> {
    let data: Option<String> = db
        .query_row("SELECT data FROM runs WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .optional()?;
    data.map(|value| Ok(serde_json::from_str(&value)?))
        .transpose()
}

/// Save run operation for the product API server.
pub(crate) fn save_run(db: &Connection, run: &StoredRun) -> Result<(), ApiError> {
    db.execute(
        "INSERT OR REPLACE INTO runs (id, flow_id, data, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![
            run.run.id,
            run.run.flow_id,
            serde_json::to_string(run)?,
            run.run.created_at
        ],
    )?;
    Ok(())
}

/// Load release checks operation for the product API server.
pub(crate) fn load_release_checks(db: &Connection) -> Result<Vec<ReleaseCheck>, ApiError> {
    let mut statement = db.prepare("SELECT data FROM release_checks ORDER BY created_at DESC")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    rows.map(|row| Ok(serde_json::from_str(&row?)?)).collect()
}

/// Save release check operation for the product API server.
pub(crate) fn save_release_check(db: &Connection, check: &ReleaseCheck) -> Result<(), ApiError> {
    db.execute(
        "INSERT OR REPLACE INTO release_checks (id, data, created_at) VALUES (?1, ?2, ?3)",
        params![check.id, serde_json::to_string(check)?, check.created_at],
    )?;
    Ok(())
}

/// Load schedules operation for the product API server.
pub(crate) fn load_schedules(db: &Connection) -> Result<Vec<Schedule>, ApiError> {
    let mut statement = db.prepare("SELECT data FROM schedules ORDER BY created_at DESC")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    rows.map(|row| Ok(serde_json::from_str(&row?)?)).collect()
}

/// Load schedule operation for the product API server.
pub(crate) fn load_schedule(db: &Connection, id: &str) -> Result<Option<Schedule>, ApiError> {
    let data: Option<String> = db
        .query_row("SELECT data FROM schedules WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .optional()?;
    data.map(|value| Ok(serde_json::from_str(&value)?))
        .transpose()
}

/// Save schedule operation for the product API server.
pub(crate) fn save_schedule(db: &Connection, schedule: &Schedule) -> Result<(), ApiError> {
    db.execute(
        "INSERT OR REPLACE INTO schedules (id, flow_id, data, next_run_at, created_at)
        VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            schedule.id,
            schedule.flow_id,
            serde_json::to_string(schedule)?,
            schedule.next_run_at,
            schedule.created_at
        ],
    )?;
    Ok(())
}
