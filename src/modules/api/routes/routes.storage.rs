use rusqlite::{params, Connection, OptionalExtension};

use super::{ApiError, Flow, StoredRun};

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
