use super::routes_settings_environment::env_first;

/// The settings that turn on GitHub App checks. Set all of them or none.
const APP_SETTINGS: [&str; 3] = [
    "GITHUB_APP_ID",
    "GITHUB_APP_PRIVATE_KEY",
    "GITHUB_APP_WEBHOOK_SECRET",
];

/// Names the missing settings when only some are set. All set or none set gives no names.
fn missing_when_half_set(is_set: impl Fn(&str) -> bool) -> Vec<&'static str> {
    let missing: Vec<&'static str> = APP_SETTINGS
        .into_iter()
        .filter(|name| !is_set(name))
        .collect();
    if missing.len() == APP_SETTINGS.len() {
        Vec::new()
    } else {
        missing
    }
}

/// Warns once at startup when the App config is half set, so the gap shows before the first
/// webhook delivery instead of as one error per delivery.
pub fn warn_if_half_set() {
    let missing = missing_when_half_set(|name| env_first(&[name]).is_some());
    if !missing.is_empty() {
        tracing::warn!(
            ?missing,
            "GitHub App config is half set: set all GitHub App settings or none"
        );
    }
}

/// The webhook secret, read with the same "is set" rule as the warning: trimmed and not empty.
#[must_use]
pub fn webhook_secret() -> Option<String> {
    trimmed(std::env::var("GITHUB_APP_WEBHOOK_SECRET").ok())
}

/// The value without surrounding whitespace, or none when nothing is left.
fn trimmed(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::{missing_when_half_set, trimmed};

    #[test]
    fn webhook_secret_is_trimmed_and_not_empty() {
        assert_eq!(trimmed(Some(" \t\n".to_owned())), None);
        assert_eq!(trimmed(Some(" key ".to_owned())), Some("key".to_owned()));
        assert_eq!(trimmed(None), None);
    }

    #[test]
    fn all_or_none_set_is_not_half_set() {
        assert_eq!(missing_when_half_set(|_| true), Vec::<&str>::new());
        assert_eq!(missing_when_half_set(|_| false), Vec::<&str>::new());
    }

    #[test]
    fn half_set_names_the_missing_settings() {
        let missing = missing_when_half_set(|name| name == "GITHUB_APP_ID");
        assert_eq!(
            missing,
            ["GITHUB_APP_PRIVATE_KEY", "GITHUB_APP_WEBHOOK_SECRET"]
        );
    }
}
