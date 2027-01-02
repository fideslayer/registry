use thiserror::Error;

#[derive(Debug, Error)]
#[error("too many requests: the limit is {per_minute} requests per minute for one {caller}. Retry in {retry_after_secs} seconds.")]
/// The limit a caller reached.
pub struct RateLimit {
    /// What the limit counts, such as a token or a user.
    pub caller: &'static str,
    /// Requests allowed in one minute.
    pub per_minute: u32,
    /// Seconds until the count starts again, also sent as `Retry-After`.
    pub retry_after_secs: u64,
}

#[derive(Debug, Error)]
#[error("bad request: invalid client telemetry: {field} {rule}. Correct it and send the batch again.")]
/// The first refused value of a telemetry batch. Neither field quotes the input.
pub struct Refusal {
    /// Path of the refused field, built only from names of the schema.
    pub field: String,
    /// The rule the field broke.
    pub rule: String,
}
