#[path = "miss_reviews.build.rs"]
/// Builds a miss report from the earlier Go Runs.
mod build;
#[path = "miss_reviews.classify.rs"]
/// Names why one earlier Go Run missed the area.
mod classify;
#[path = "miss_reviews.controller.rs"]
/// HTTP handlers for miss reports.
pub(crate) mod controller;
#[path = "miss_reviews.facts.rs"]
/// Loads the earlier Go Runs of a System.
mod facts;
#[path = "miss_reviews.offers.rs"]
/// Maps causes to the improvements a report offers.
mod offers;
#[path = "miss_reviews.store.rs"]
/// Stores miss reports.
mod store;

pub(crate) use controller::{create_miss_review, get_miss_review, list_miss_reviews};

#[cfg(test)]
#[path = "miss_reviews.service_tests.rs"]
mod service_tests;
