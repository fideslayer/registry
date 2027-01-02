//! A startup failure reaches the log pipeline, not only stderr.

#[cfg(test)]
mod startup {
    use std::process::Command;

    #[test]
    fn startup_error_is_logged_before_exit() {
        let output = Command::new(env!("CARGO_BIN_EXE_registry"))
            .env_clear()
            .output()
            .unwrap();
        let logs = String::from_utf8_lossy(&output.stdout);
        assert!(!output.status.success());
        assert!(logs.contains("Registry API stopped"), "{logs}");
    }
}
