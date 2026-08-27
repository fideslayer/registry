/// Internal query-builder mutation helpers.
#[path = "api.query_mutations.rs"]
mod mutations;
/// Internal query-builder read helpers.
#[path = "api.query_reads.rs"]
mod reads;

pub(crate) use mutations::execute;
pub(crate) use reads::{query_map, query_optional};
