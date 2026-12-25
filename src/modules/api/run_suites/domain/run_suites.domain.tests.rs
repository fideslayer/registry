include!("run_suites.domain.part_1.tests.rs");
include!("run_suites.domain.part_2.tests.rs");
include!("run_suites.domain.part_3.tests.rs");
#[path = "../flow_reports/run_suites.flow_reports.tests.rs"]
mod flow_reports_tests;
