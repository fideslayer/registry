use chrono::{DateTime, Datelike, Duration, NaiveTime, Utc, Weekday};

use super::ApiError;

/// Validates schedule inputs and returns the first future weekday occurrence.
pub(crate) fn next_weekday_run(
    local_time: &str,
    timezone: &str,
    after: DateTime<Utc>,
) -> Result<String, ApiError> {
    if timezone.trim().is_empty() {
        return Err(ApiError::BadRequest("timezone is required".to_string()));
    }
    let time = NaiveTime::parse_from_str(local_time, "%H:%M")
        .map_err(|_error| ApiError::BadRequest("local_time must use HH:MM".to_string()))?;
    let mut candidate = after.date_naive().and_time(time).and_utc();
    while candidate <= after || is_weekend(candidate.weekday()) {
        candidate += Duration::days(1);
    }
    Ok(candidate.to_rfc3339())
}

/// Computes the next weekday occurrence after the just-processed occurrence.
pub(crate) fn following_weekday_run(
    local_time: &str,
    timezone: &str,
    scheduled_for: &str,
) -> Result<String, ApiError> {
    let after = DateTime::parse_from_rfc3339(scheduled_for)
        .map_err(|_error| ApiError::BadRequest("scheduled_for is invalid".to_string()))?
        .with_timezone(&Utc)
        + Duration::seconds(1);
    next_weekday_run(local_time, timezone, after)
}

/// Returns true when a timestamp is due at the supplied clock time.
pub(crate) fn is_due(next_run_at: &str, now: DateTime<Utc>) -> Result<bool, ApiError> {
    let next = DateTime::parse_from_rfc3339(next_run_at)
        .map_err(|_error| ApiError::BadRequest("next_run_at is invalid".to_string()))?
        .with_timezone(&Utc);
    Ok(next <= now)
}

/// Returns whether a weekday is outside the business-day cadence.
const fn is_weekend(day: Weekday) -> bool {
    matches!(day, Weekday::Sat | Weekday::Sun)
}
