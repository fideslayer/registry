use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use opentelemetry::{
    global,
    metrics::{Counter, Meter},
};

/// Flow ids already counted as API-only, so each Flow counts once per process.
// shortcut: the set grows for the process lifetime, bound it or move dedup to storage when flow counts grow large
pub(super) fn api_only_seen() -> &'static Mutex<HashSet<String>> {
    static SEEN: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    SEEN.get_or_init(|| Mutex::new(HashSet::new()))
}

/// Records a Flow id and returns true only the first time it is seen.
pub(super) fn first_api_only_sighting(seen: &mut HashSet<String>, flow_id: &str) -> bool {
    seen.insert(flow_id.to_string())
}

/// Counts evidence Flows that skip browser evidence, on the global meter.
/// The counter binds the meter of its first call, so call it only after telemetry init.
pub(super) fn api_only_flows() -> &'static Counter<u64> {
    static API_ONLY: OnceLock<Counter<u64>> = OnceLock::new();
    API_ONLY.get_or_init(|| api_only_counter(&global::meter("fideslayer-registry")))
}

/// The API-only Flow counter on `meter`.
pub(super) fn api_only_counter(meter: &Meter) -> Counter<u64> {
    meter
        .u64_counter("registry.evidence.api_only_flow")
        .with_description(
            "Evidence Flows classified as API-only, so browser evidence is not required",
        )
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use opentelemetry::metrics::MeterProvider as _;
    use opentelemetry_sdk::metrics::data::{
        AggregatedMetrics, MetricData, ResourceMetrics, ScopeMetrics, SumDataPoint,
    };
    use opentelemetry_sdk::metrics::{InMemoryMetricExporter, PeriodicReader, SdkMeterProvider};

    #[test]
    fn api_only_counter_records_one_value() {
        let exporter = InMemoryMetricExporter::default();
        let provider = SdkMeterProvider::builder()
            .with_reader(PeriodicReader::builder(exporter.clone()).build())
            .build();
        api_only_counter(&provider.meter("registry-test")).add(1, &[]);
        provider.force_flush().expect("flush metrics");
        let metrics = exporter.get_finished_metrics().expect("finished metrics");
        let count: u64 = metrics
            .iter()
            .flat_map(ResourceMetrics::scope_metrics)
            .flat_map(ScopeMetrics::metrics)
            .filter(|metric| metric.name() == "registry.evidence.api_only_flow")
            .map(|metric| match metric.data() {
                AggregatedMetrics::U64(MetricData::Sum(sum)) => {
                    sum.data_points().map(SumDataPoint::value).sum()
                }
                _ => 0,
            })
            .sum();
        assert_eq!(count, 1, "one value recorded: {metrics:?}");
    }

    #[test]
    fn api_only_flow_counts_once_per_flow() {
        let mut seen = HashSet::new();

        assert!(first_api_only_sighting(&mut seen, "flow-a"));
        assert!(!first_api_only_sighting(&mut seen, "flow-a"));
        assert!(first_api_only_sighting(&mut seen, "flow-b"));
    }
}
