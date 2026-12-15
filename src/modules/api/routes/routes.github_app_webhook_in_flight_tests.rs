use std::sync::Arc;

use opentelemetry::metrics::MeterProvider as _;
use opentelemetry_sdk::metrics::data::{
    AggregatedMetrics, MetricData, ResourceMetrics, ScopeMetrics, SumDataPoint,
};
use opentelemetry_sdk::metrics::{InMemoryMetricExporter, PeriodicReader, SdkMeterProvider};
use tokio::sync::Semaphore;

use super::{acquire_from, dropped_counter, MAX_IN_FLIGHT};
use crate::modules::api::service::github_app_webhook_delivery::PullTarget;

/// Uses its own permits and meter provider, not the global ones, so other tests in the same
/// process cannot change what it sees.
#[test]
fn a_check_past_the_limit_is_dropped_and_counted() {
    let exporter = InMemoryMetricExporter::default();
    let provider = SdkMeterProvider::builder()
        .with_reader(PeriodicReader::builder(exporter.clone()).build())
        .build();
    let dropped = dropped_counter(&provider.meter("registry-test"));
    let permits = Arc::new(Semaphore::new(MAX_IN_FLIGHT));
    let target = PullTarget {
        repository_id: "1".to_string(),
        repository: "owner/name".to_string(),
        pr_number: 1,
        head_sha: "abc".to_string(),
    };
    let span = tracing::Span::none();
    let take = || acquire_from(&permits, &dropped, &target, &span);
    let held: Vec<_> = std::iter::repeat_with(|| take().expect("free permit"))
        .take(MAX_IN_FLIGHT)
        .collect();
    assert!(take().is_none(), "check past the limit");
    provider.force_flush().expect("flush metrics");
    let metrics = exporter.get_finished_metrics().expect("finished metrics");
    let count: u64 = metrics
        .iter()
        .flat_map(ResourceMetrics::scope_metrics)
        .flat_map(ScopeMetrics::metrics)
        .filter(|metric| metric.name() == "registry.github_app.webhook_check.dropped")
        .map(|metric| match metric.data() {
            AggregatedMetrics::U64(MetricData::Sum(sum)) => {
                sum.data_points().map(SumDataPoint::value).sum()
            }
            _ => 0,
        })
        .sum();
    assert_eq!(count, 1, "one drop counted: {metrics:?}");
    drop(held);
}
