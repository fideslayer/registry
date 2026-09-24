use serde::{Deserialize, Deserializer, Serialize};

use crate::modules::api::service::ApiError;

#[cfg(test)]
#[path = "tags_tests.rs"]
mod tests;

/// Maximum number of tags accepted from one request.
const MAX_TAGS: usize = 20;
/// Maximum Unicode scalar length of one retained tag.
const MAX_TAG_LENGTH: usize = 64;

/// Validated, deduplicated collection of user-assigned labels for finding and grouping resources.
///
/// Construction trims whitespace, drops blank entries, rejects at most 20 raw entries and
/// tags longer than 64 Unicode scalars, and deduplicates case-insensitively while retaining
/// the first display spelling and input order.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, utoipa::ToSchema)]
#[serde(transparent)]
#[schema(value_type = Vec<String>)]
pub(crate) struct Tags(Vec<String>);

impl Tags {
    /// Reports whether no tags remain after normalization.
    pub(crate) const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl AsRef<[String]> for Tags {
    fn as_ref(&self) -> &[String] {
        &self.0
    }
}

impl TryFrom<Vec<String>> for Tags {
    type Error = ApiError;

    /// Validates and normalizes raw tags, trimming whitespace, dropping blanks,
    /// and deduplicating case-insensitively while retaining the first spelling.
    fn try_from(tags: Vec<String>) -> Result<Self, Self::Error> {
        if tags.len() > MAX_TAGS {
            return Err(ApiError::BadRequest(
                "at most 20 tags are allowed".to_string(),
            ));
        }
        let mut normalized: Vec<String> = Vec::with_capacity(tags.len());
        for tag in tags {
            let trimmed = tag.trim();
            if trimmed.is_empty() {
                continue;
            }
            if trimmed.chars().count() > MAX_TAG_LENGTH {
                return Err(ApiError::BadRequest(
                    "each tag must contain between 1 and 64 characters".to_string(),
                ));
            }
            if !normalized
                .iter()
                .any(|saved: &String| saved.eq_ignore_ascii_case(trimmed))
            {
                normalized.push(trimmed.to_string());
            }
        }
        Ok(Self(normalized))
    }
}

impl<'de> Deserialize<'de> for Tags {
    /// Validates and normalizes tags while decoding the JSON boundary.
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = Vec::<String>::deserialize(deserializer)?;
        Tags::try_from(raw).map_err(|error| match error {
            ApiError::BadRequest(message) => serde::de::Error::custom(message),
            other => serde::de::Error::custom(other.to_string()),
        })
    }

    fn deserialize_in_place<D>(deserializer: D, place: &mut Self) -> Result<(), D::Error>
    where
        D: Deserializer<'de>,
    {
        *place = Self::deserialize(deserializer)?;
        Ok(())
    }
}
