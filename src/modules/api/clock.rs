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
fn format_rfc3339(ts: jiff::Timestamp) -> String {
    let base = ts
        .to_zoned_datetime(jiff::tz::TimeZone::UTC)
        .strftime("%Y-%m-%dT%H:%M:%S")
        .to_string();
    let digits = format!("{:09}", ts.subsec_nanosecond().rem_euclid(1_000_000_000));
    let significant = digits.trim_end_matches('0').len();
    let width = match significant {
        0 => 0,
        1..=3 => 3,
        4..=6 => 6,
        _ => 9,
    };
    let fraction = if width == 0 {
        String::new()
    } else {
        format!(".{}", digits.chars().take(width).collect::<String>())
    };
    format!("{base}{fraction}+00:00")
}

#[cfg(test)]
#[path = "clock_tests.rs"]
mod tests;
