//! Provides the current time in the forms the API stores and signs with.

/// Returns the current Unix time in whole seconds.
pub(crate) fn now_unix() -> i64 {
    jiff::Timestamp::now().as_second()
}

/// Returns the current UTC time as an RFC 3339 string with a numeric `+00:00` offset.
pub(crate) fn now_rfc3339() -> String {
    format_rfc3339(jiff::Timestamp::now())
}

/// Formats a timestamp the way chrono's `to_rfc3339` did, so stored and signed text stays stable.
///
/// chrono writes no fraction for a whole second, otherwise the shortest of 3, 6 or 9 digits that
/// is exact. jiff's fixed-precision `%.3f`, `%.6f` and `%.9f` directives print exactly those digits.
fn format_rfc3339(ts: jiff::Timestamp) -> String {
    let nanos = ts.subsec_nanosecond().rem_euclid(1_000_000_000);
    let format = match nanos {
        0 => "%Y-%m-%dT%H:%M:%S%:z",
        _ if nanos.rem_euclid(1_000_000) == 0 => "%Y-%m-%dT%H:%M:%S%.3f%:z",
        _ if nanos.rem_euclid(1_000) == 0 => "%Y-%m-%dT%H:%M:%S%.6f%:z",
        _ => "%Y-%m-%dT%H:%M:%S%.9f%:z",
    };
    ts.to_zoned_datetime(jiff::tz::TimeZone::UTC)
        .strftime(format)
        .to_string()
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
