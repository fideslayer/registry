use serde::Serialize;
use utoipa::ToSchema;

use super::ApiError;

/// Declares each kind with its `NotFound` error and the words for a person.
macro_rules! resources {
    ($($kind:ident $constant:ident $words:literal,)+) => {
        #[derive(Clone, Copy, Debug, Serialize, ToSchema)]
        #[serde(rename_all = "snake_case")]
        /// The kind of thing that a `not_found` answer is about.
        pub enum Resource {
            $(#[doc = $words] $kind,)+
        }

        impl Resource {
            /// The words for a person.
            pub(super) const fn words(self) -> &'static str {
                match self {
                    $(Self::$kind => $words,)+
                }
            }
        }

        impl ApiError {
            $(#[doc = $words] pub(crate) const $constant: Self = Self::NotFound(Resource::$kind);)+
        }
    };
}

resources! {
    System NO_SYSTEM "System",
    Flow NO_FLOW "Flow",
    Run NO_RUN "Run",
    Report NO_REPORT "report",
    Plan NO_PLAN "plan",
    PlanArea NO_PLAN_AREA "plan area",
    MissReview NO_MISS_REVIEW "miss review",
    MissAction NO_MISS_ACTION "miss action",
    RepositoryLink NO_REPOSITORY_LINK "repository link",
    PullRequest NO_PULL_REQUEST "pull request",
    Workspace NO_WORKSPACE "Workspace or membership",
    TokenProfile NO_TOKEN_PROFILE "token profile",
    Artifact NO_ARTIFACT "artifact",
    NotApplicableRecord NO_NOT_APPLICABLE_RECORD "not-applicable record",
}
