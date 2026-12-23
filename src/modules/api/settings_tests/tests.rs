use super::*;

#[path = "../environment_settings/test_support.rs"]
mod environment_settings_test_support;
use environment_settings_test_support::*;
#[path = "../environment_settings/legacy_json_load_tests.rs"]
/// Verifies that legacy settings JSON no longer loads environments.
mod environment_legacy_json_load_tests;
#[path = "../environment_settings/prompt_normalization_tests.rs"]
/// Verifies environment prompt normalization.
mod environment_prompt_normalization_tests;
#[path = "../environment_settings/contract_tests.rs"]
/// Verifies environment settings configuration and persistence contracts.
mod environment_settings_contract_tests;
#[path = "../environment_settings/storage_tests.rs"]
/// Verifies environment settings persistence through server storage.
mod environment_settings_storage_tests;
