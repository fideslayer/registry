use postgres::{Client, NoTls};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, Once};

static TEST_DATABASE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

static REGISTER: Once = Once::new();

/// Isolated databases this test process created, with the admin URL that can drop them.
static CREATED: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

/// Runs at process exit, also after a failed test: drops every database this process created.
/// shortcut: tests are not drop-guarded one by one; cargo nextest runs one test per process, so
/// process exit is the teardown. A killed process still leaks its database.
/// The work runs on a fresh thread: at exit the calling thread's local data may be destroyed, and a
/// panic must never unwind out of this `extern "C"` function.
extern "C" fn drop_created_databases() {
    let created = std::mem::take(
        &mut *CREATED
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    );
    let worker = std::thread::Builder::new().spawn(move || {
        for (admin_url, name) in created {
            if let Ok(mut admin) = Client::connect(&admin_url, NoTls) {
                // WITH (FORCE) needs PostgreSQL 13 or newer; an older server gets a plain drop.
                if admin
                    .batch_execute(&format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)"))
                    .is_err()
                {
                    drop(admin.batch_execute(&format!("DROP DATABASE IF EXISTS {name}")));
                }
            }
        }
    });
    if let Ok(worker) = worker {
        drop(worker.join());
    }
}

pub(super) fn test_database() -> Client {
    Client::connect(&test_database_url(), NoTls).expect("PostgreSQL test database")
}

pub(super) fn test_database_url() -> String {
    let base = std::env::var("TEST_DATABASE_URL").expect(
        "TEST_DATABASE_URL must point at PostgreSQL; tests create isolated databases on that server",
    );
    std::thread::spawn(move || {
        let (prefix, _) = base
            .rsplit_once('/')
            .expect("TEST_DATABASE_URL includes a database name");
        let database_name = format!(
            "registry_test_{}_{}",
            std::process::id(),
            TEST_DATABASE_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        );
        let admin_url = format!("{prefix}/postgres");
        let mut admin = Client::connect(&admin_url, NoTls).expect("PostgreSQL test server");
        admin
            .batch_execute(&format!("CREATE DATABASE {database_name}"))
            .expect("create isolated PostgreSQL test database");
        // SAFETY: the callback is a plain `extern "C"` function that takes no arguments.
        REGISTER.call_once(|| {
            // SAFETY: see above.
            if unsafe { libc::atexit(drop_created_databases) } != 0 {
                eprintln!("atexit registration failed; test databases of this process will leak");
            }
        });
        CREATED
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push((admin_url, database_name.clone()));
        format!("{prefix}/{database_name}")
    })
    .join()
    .expect("test database worker did not panic")
}
