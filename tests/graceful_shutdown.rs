//! SIGTERM stops the server cleanly and flushes queued telemetry. Needs `TEST_DATABASE_URL`.

#[cfg(test)]
mod sigterm {
    use std::{
        env,
        io::{BufRead as _, BufReader, Read as _, Write as _},
        net::TcpListener,
        process::{Command, Stdio},
        sync::mpsc,
        thread,
        time::Duration,
    };

    use postgres::{Client, NoTls};

    /// Accepts OTLP posts and reports each request path.
    fn collector() -> (String, mpsc::Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut reader = BufReader::new(stream.unwrap());
                let (mut head, mut length) = (String::new(), 0);
                while reader.read_line(&mut head).unwrap() > 2 {
                    let line = head.lines().last().unwrap().to_ascii_lowercase();
                    if let Some(value) = line.strip_prefix("content-length:") {
                        length = value.trim().parse().unwrap();
                    }
                }
                reader.read_exact(&mut vec![0; length]).unwrap();
                let reply = b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
                reader.get_mut().write_all(reply).unwrap();
                sender
                    .send(head.lines().next().unwrap().to_owned())
                    .unwrap();
            }
        });
        (url, receiver)
    }

    #[test]
    fn sigterm_exits_cleanly_and_flushes_queued_logs() {
        let base = env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL is required");
        let name = format!("registry_shutdown_{}", std::process::id());
        let mut admin = Client::connect(&base, NoTls).unwrap();
        admin
            .batch_execute(&format!("CREATE DATABASE {name}"))
            .unwrap();
        let database = format!("{}/{name}", base.rsplit_once('/').unwrap().0);
        let (endpoint, requests) = collector();
        let mut server = Command::new(env!("CARGO_BIN_EXE_registry"))
            .env("API_BIND_ADDR", "127.0.0.1:0")
            .env("API_DATABASE_URL", database)
            .env("API_ARTIFACTS_DIR", env::temp_dir().join(&name))
            .env("AUTH_SERVICE_URL", "http://127.0.0.1:1")
            .env("AUTH_SERVICE_API_KEY", "test")
            .env("OTEL_EXPORTER_OTLP_ENDPOINT", endpoint)
            // No periodic export: only the shutdown flush can send the logs.
            .env("OTEL_BLRP_SCHEDULE_DELAY", "600000")
            .env_remove("RUST_LOG")
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        // Kills the server if it does not start or exit within the limit, so the test cannot hang.
        let (done, finished) = mpsc::channel::<()>();
        let server_pid = server.id().to_string();
        thread::spawn(move || {
            if finished.recv_timeout(Duration::from_secs(60))
                == Err(mpsc::RecvTimeoutError::Timeout)
            {
                Command::new("kill")
                    .args(["-KILL", &server_pid])
                    .status()
                    .unwrap();
            }
        });
        let mut lines = BufReader::new(server.stdout.take().unwrap()).lines();
        assert!(lines.any(|line| line.unwrap().contains("Registry API listening")));

        let pid = server.id().to_string();
        assert!(Command::new("kill")
            .args(["-TERM", &pid])
            .status()
            .unwrap()
            .success());
        let output: Vec<String> = lines.map(Result::unwrap).collect();
        let status = server.wait().unwrap();
        drop(done);

        admin
            .batch_execute(&format!("DROP DATABASE {name} WITH (FORCE)"))
            .unwrap();
        let _removed: std::io::Result<()> = std::fs::remove_dir_all(env::temp_dir().join(&name));
        assert!(status.success(), "{status}: {output:?}");
        let mut paths = std::iter::from_fn(|| requests.recv_timeout(Duration::from_secs(1)).ok());
        assert!(
            paths.any(|path| path.starts_with("POST /v1/logs")),
            "{output:?}"
        );
    }
}
