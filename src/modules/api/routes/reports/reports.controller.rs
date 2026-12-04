//! Report route handlers organized by read and mutation operations.

use axum::http::HeaderMap;

use super::{
    ApiError, AppState, Arc, AxumPath, CreateReportRequest, Json, Report, State,
    UpdateReportRequest,
};
use crate::modules::api::service::reports_service::{
    create_report as create_report_service, delete_report as delete_report_service,
    get_report as get_report_service, list_reports as list_reports_service,
    update_report as update_report_service,
};

include!("controller_read.rs");
include!("controller_mutation.rs");
