use serde::{Deserialize, Serialize};

use super::{RemoteTraceExportStatus, TraceCorrelationStatus, TraceStatus};

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Trace review status shown alongside the Evidence Bundle.
pub struct TraceReviewStatus {
    /// Local trace capture status value for this API data type.
    pub(crate) trace_status: TraceStatus,
    /// Local trace capture reason value for this API data type.
    pub(crate) trace_status_reason: Option<String>,
    /// Remote trace export status value for this API data type.
    pub(crate) remote_trace_export_status: RemoteTraceExportStatus,
    /// Remote trace export reason value for this API data type.
    pub(crate) remote_trace_export_status_reason: Option<String>,
    /// Trace correlation status value for this API data type.
    pub(crate) trace_correlation_status: TraceCorrelationStatus,
    /// Trace correlation reason value for this API data type.
    pub(crate) trace_correlation_status_reason: Option<String>,
    /// Trace id value for this API data type.
    pub(crate) trace_id: Option<String>,
    /// Traceparent value for this API data type.
    pub(crate) traceparent: Option<String>,
    /// Harness job id value for this API data type.
    pub(crate) harness_job_id: Option<String>,
}
