use opentelemetry::global;
use opentelemetry_sdk::metrics::data::{ResourceMetrics, ScopeMetrics};
use opentelemetry_sdk::metrics::{InMemoryMetricExporter, PeriodicReader, SdkMeterProvider};

use super::{acquire, MAX_IN_FLIGHT};
use crate::modules::api::service::github_app_webhook_delivery::PullTarget;

/// The only test that takes webhook permits or reads the drop counter, so the global meter
/// provider it sets is the one the counter binds to.
#[test]
fn a_check_past_the_limit_is_dropped_and_counted() {
    let exporter = InMemoryMetricExporter::default();
    let provider = SdkMeterProvider::builder()
        .with_reader(PeriodicReader::builder(exporter.clone()).build())
        .build();
    global::set_meter_provider(provider.clone());
    let target = PullTarget {
        repository_id: "1".to_string(),
        repository: "owner/name".to_string(),
        pr_number: 1,
        head_sha: "abc".to_string(),
    };
    let span = tracing::Span::none();
    let permits: Vec<_> = std::iter::repeat_with(|| acquire(&target, &span).expect("free permit"))
        .take(MAX_IN_FLIGHT)
        .collect();
    assert!(acquire(&target, &span).is_none(), "check past the limit");
    provider.force_flush().expect("flush metrics");
    let metrics = exporter.get_finished_metrics().expect("finished metrics");
    let counted = metrics
        .iter()
        .flat_map(ResourceMetrics::scope_metrics)
        .flat_map(ScopeMetrics::metrics)
        .any(|metric| metric.name() == "registry.github_app.webhook_check.dropped");
    assert!(counted, "drop counter exported: {metrics:?}");
    drop(permits);
}
