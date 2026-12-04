//! End-to-end contract coverage for Registry-owned workspace import plans.

use std::{env, fs, sync::Arc};

use postgres::{Client, NoTls};
use registry::modules::api::{
    routes::router::build_router,
    service::{AppState, Settings},
};
use serde_json::{json, Value};
use uuid::Uuid;

include!("workspace_import_plan/support.rs");

include!("workspace_import_plan/registry_import_plan_tests.rs");
