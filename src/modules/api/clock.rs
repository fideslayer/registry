//! Provides the current time in the forms the API stores and signs with.

/// Returns the current Unix time in whole seconds.
pub(crate) fn now_unix() -> i64 {
    jiff::Timestamp::now().as_second()
}

/// Returns the current UTC time as an RFC 3339 string with a numeric `+00:00` offset.
pub(crate) fn now_rfc3339() -> String {
    jiff::Timestamp::now()
        .to_zoned(jiff::tz::TimeZone::UTC)
        .strftime("%Y-%m-%dT%H:%M:%S%.f%:z")
        .to_string()
}

#[cfg(test)]
#[path = "clock_tests.rs"]
mod tests;
