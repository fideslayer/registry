#[path = "miss_reviews.apply.rs"]
/// Applies one improvement of a report.
pub(crate) mod apply;
#[path = "miss_reviews.build.rs"]
/// Builds a miss report from the earlier Go Runs.
mod build;
#[path = "miss_reviews.classify.rs"]
/// Names why one earlier Go Run missed the area.
mod classify;
#[path = "miss_reviews.controller.rs"]
/// HTTP handlers for miss reports.
pub(crate) mod controller;
#[path = "miss_reviews.custom.rs"]
/// Adds an improvement the user wrote.
pub(crate) mod custom;
#[path = "miss_reviews.effects.rs"]
/// Drafts a Flow or records a rule for an applied improvement.
mod effects;
#[path = "miss_reviews.facts.rs"]
/// Loads the earlier Go Runs of a System.
mod facts;
#[path = "miss_reviews.offers.rs"]
/// Maps causes to the improvements a report offers.
mod offers;
#[path = "miss_reviews.rerun.rs"]
/// Starts new Runs for the pull requests an earlier Go missed.
pub(crate) mod rerun;
#[path = "miss_reviews.rerun_types.rs"]
/// Response of a rerun.
pub(crate) mod rerun_types;
#[path = "miss_reviews.store.rs"]
/// Stores miss reports.
mod store;

pub(crate) use controller::{create_miss_review, get_miss_review, list_miss_reviews};

#[cfg(test)]
#[path = "miss_reviews.service_tests.rs"]
mod service_tests;

#[cfg(test)]
#[path = "miss_reviews.apply_tests.rs"]
mod apply_tests;

#[cfg(test)]
#[path = "miss_reviews.custom_tests.rs"]
mod custom_tests;
